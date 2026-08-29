use async_trait::async_trait;
use redis::aio::ConnectionManager;
use redis::streams::{StreamReadOptions, StreamReadReply};
use redis::{AsyncCommands, Value};
use std::time::Duration;
use tracing::{error, info, warn};
use umbrust_core::error::{ClusterError, UmbrustError};
use umbrust_core::traits::{ClusterQueue, RequestSpec};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum PoisonPolicy {
    #[default]
    AutoAck,
    DeadLetter {
        dlq_queue: String,
    },
}

#[derive(Debug, Clone)]
pub struct RedisClusterQueueConfig {
    pub consumer_group: String,
    pub poison_policy: PoisonPolicy,
}

impl RedisClusterQueueConfig {
    pub fn new(consumer_group: impl Into<String>) -> Self {
        Self {
            consumer_group: consumer_group.into(),
            poison_policy: PoisonPolicy::default(),
        }
    }

    pub fn with_poison_policy(mut self, policy: PoisonPolicy) -> Self {
        self.poison_policy = policy;
        self
    }
}

/// Pure helper to deserialize payload bytes into RequestSpec.
pub fn parse_stream_payload(bytes: &[u8]) -> Result<RequestSpec, serde_json::Error> {
    serde_json::from_slice::<RequestSpec>(bytes)
}

/// Parsed stream item from Redis response.
#[derive(Debug, Clone, PartialEq)]
pub struct ParsedStreamItem {
    pub task_id: String,
    pub result: Result<RequestSpec, String>,
}

/// Pure parser for XAUTOCLAIM response Value.
pub fn parse_xautoclaim_response(claim_res: &Value) -> Vec<ParsedStreamItem> {
    let mut reclaimed = Vec::new();
    if let Value::Bulk(items) = claim_res {
        if items.len() >= 2 {
            if let Value::Bulk(ref entries) = items[1] {
                for entry in entries {
                    if let Value::Bulk(ref pair) = entry {
                        if pair.len() == 2 {
                            if let Value::Data(ref id_bytes) = pair[0] {
                                let id_str = String::from_utf8_lossy(id_bytes).to_string();
                                let mut found_payload = false;

                                if let Value::Bulk(ref fields) = pair[1] {
                                    for i in (0..fields.len()).step_by(2) {
                                        if i + 1 < fields.len() {
                                            if let (Value::Data(ref k), Value::Data(ref v)) =
                                                (&fields[i], &fields[i + 1])
                                            {
                                                if k == b"payload" {
                                                    found_payload = true;
                                                    match parse_stream_payload(v) {
                                                        Ok(spec) => {
                                                            reclaimed.push(ParsedStreamItem {
                                                                task_id: id_str.clone(),
                                                                result: Ok(spec),
                                                            })
                                                        }
                                                        Err(e) => {
                                                            reclaimed.push(ParsedStreamItem {
                                                                task_id: id_str.clone(),
                                                                result: Err(e.to_string()),
                                                            })
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }

                                if !found_payload {
                                    reclaimed.push(ParsedStreamItem {
                                        task_id: id_str,
                                        result: Err(
                                            "Missing or non-data payload field in stream entry"
                                                .to_string(),
                                        ),
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    reclaimed
}

pub struct RedisClusterQueue {
    connection: ConnectionManager,
    config: RedisClusterQueueConfig,
}

impl RedisClusterQueue {
    pub async fn new(
        redis_url: &str,
        consumer_group: impl Into<String>,
    ) -> Result<Self, UmbrustError> {
        let config = RedisClusterQueueConfig::new(consumer_group);
        Self::with_config(redis_url, config).await
    }

    pub async fn with_config(
        redis_url: &str,
        config: RedisClusterQueueConfig,
    ) -> Result<Self, UmbrustError> {
        let client =
            redis::Client::open(redis_url).map_err(|e| ClusterError::Redis(e.to_string()))?;
        let connection = ConnectionManager::new(client)
            .await
            .map_err(|e| ClusterError::Redis(e.to_string()))?;
        Ok(Self { connection, config })
    }

    pub fn consumer_group(&self) -> &str {
        &self.config.consumer_group
    }

    pub async fn ensure_group(&self, queue_name: &str) -> Result<(), UmbrustError> {
        let mut conn = self.connection.clone();
        let cmd_res: Result<(), redis::RedisError> = redis::cmd("XGROUP")
            .arg("CREATE")
            .arg(queue_name)
            .arg(&self.config.consumer_group)
            .arg("0")
            .arg("MKSTREAM")
            .query_async(&mut conn)
            .await;

        match cmd_res {
            Ok(_) => {
                info!(
                    stream = queue_name,
                    group = %self.config.consumer_group,
                    "Created Redis Stream consumer group"
                )
            }
            Err(e) => {
                let err_msg = e.to_string();
                if !err_msg.contains("BUSYGROUP") {
                    return Err(ClusterError::Redis(err_msg).into());
                }
            }
        }
        Ok(())
    }

    pub async fn handle_poisoned_task(
        &self,
        queue_name: &str,
        task_id: &str,
        error_msg: &str,
    ) -> Result<(), UmbrustError> {
        match &self.config.poison_policy {
            PoisonPolicy::AutoAck => {
                warn!(
                    stream = queue_name,
                    task_id = task_id,
                    error = error_msg,
                    "Poisoned task encountered; auto-acknowledging to drain PEL per policy"
                );
                self.acknowledge(queue_name, task_id).await?;
            }
            PoisonPolicy::DeadLetter { dlq_queue } => {
                error!(
                    stream = queue_name,
                    dlq = dlq_queue,
                    task_id = task_id,
                    error = error_msg,
                    "Poisoned task routed to DLQ stream and acknowledged"
                );
                let mut conn = self.connection.clone();
                let _: String = conn
                    .xadd(
                        dlq_queue,
                        "*",
                        &[
                            ("origin_stream", queue_name),
                            ("origin_id", task_id),
                            ("error", error_msg),
                        ],
                    )
                    .await
                    .map_err(|e| ClusterError::Redis(e.to_string()))?;
                self.acknowledge(queue_name, task_id).await?;
            }
        }
        Ok(())
    }

    pub async fn claim_stale_tasks(
        &self,
        queue_name: &str,
        consumer_id: &str,
        min_idle_time: Duration,
    ) -> Result<Vec<(String, RequestSpec)>, UmbrustError> {
        let mut conn = self.connection.clone();
        let min_idle_ms = min_idle_time.as_millis() as u64;
        let mut cursor = "0-0".to_string();
        let mut reclaimed = Vec::new();

        // Drain up to 200 stale tasks paginating with cursor
        for _ in 0..4 {
            let claim_res: Value = redis::cmd("XAUTOCLAIM")
                .arg(queue_name)
                .arg(&self.config.consumer_group)
                .arg(consumer_id)
                .arg(min_idle_ms)
                .arg(&cursor)
                .arg("COUNT")
                .arg(50)
                .query_async(&mut conn)
                .await
                .map_err(|e| ClusterError::Redis(e.to_string()))?;

            if let Value::Bulk(ref items) = claim_res {
                if let Some(Value::Data(ref next_cursor_bytes)) = items.first() {
                    cursor = String::from_utf8_lossy(next_cursor_bytes).to_string();
                }
            }

            let parsed_items = parse_xautoclaim_response(&claim_res);
            if parsed_items.is_empty() {
                break;
            }

            for item in parsed_items {
                match item.result {
                    Ok(spec) => reclaimed.push((item.task_id, spec)),
                    Err(err_msg) => {
                        self.handle_poisoned_task(queue_name, &item.task_id, &err_msg)
                            .await?;
                    }
                }
            }

            if cursor == "0-0" || cursor.is_empty() {
                break;
            }
        }

        if !reclaimed.is_empty() {
            info!(
                stream = queue_name,
                count = reclaimed.len(),
                "Reclaimed abandoned pending tasks via XAUTOCLAIM"
            );
        }

        Ok(reclaimed)
    }
}

#[async_trait]
impl ClusterQueue for RedisClusterQueue {
    async fn enqueue(&self, queue_name: &str, spec: &RequestSpec) -> Result<(), UmbrustError> {
        let serialized =
            serde_json::to_string(spec).map_err(|e| ClusterError::Serialization(e.to_string()))?;
        let mut conn = self.connection.clone();

        let _: String = conn
            .xadd(queue_name, "*", &[("payload", serialized)])
            .await
            .map_err(|e| ClusterError::Redis(e.to_string()))?;

        Ok(())
    }

    async fn dequeue(
        &self,
        queue_name: &str,
        consumer_id: &str,
    ) -> Result<Option<(String, RequestSpec)>, UmbrustError> {
        let mut conn = self.connection.clone();
        let opts = StreamReadOptions::default()
            .group(&self.config.consumer_group, consumer_id)
            .count(1)
            .block(500);

        let reply: Result<StreamReadReply, redis::RedisError> =
            conn.xread_options(&[queue_name], &[">"], &opts).await;

        match reply {
            Ok(rep) => {
                for stream_key in rep.keys {
                    if let Some(stream_id) = stream_key.ids.into_iter().next() {
                        let id = stream_id.id;
                        if let Some(v) = stream_id.map.get("payload") {
                            if let Value::Data(bytes) = v {
                                match parse_stream_payload(bytes) {
                                    Ok(spec) => return Ok(Some((id, spec))),
                                    Err(e) => {
                                        self.handle_poisoned_task(queue_name, &id, &e.to_string())
                                            .await?;
                                        return Ok(None);
                                    }
                                }
                            } else {
                                self.handle_poisoned_task(
                                    queue_name,
                                    &id,
                                    "Payload field is not Value::Data",
                                )
                                .await?;
                                return Ok(None);
                            }
                        } else {
                            self.handle_poisoned_task(
                                queue_name,
                                &id,
                                "Missing payload field in stream entry",
                            )
                            .await?;
                            return Ok(None);
                        }
                    }
                }
                Ok(None)
            }
            Err(e) => {
                let err_str = e.to_string();
                if err_str.contains("NOGROUP") {
                    self.ensure_group(queue_name).await?;
                    Ok(None)
                } else {
                    Err(ClusterError::Redis(err_str).into())
                }
            }
        }
    }

    async fn acknowledge(&self, queue_name: &str, task_id: &str) -> Result<(), UmbrustError> {
        let mut conn = self.connection.clone();
        let _: () = conn
            .xack(queue_name, &self.config.consumer_group, &[task_id])
            .await
            .map_err(|e| ClusterError::Redis(e.to_string()))?;
        Ok(())
    }

    async fn claim_stale(
        &self,
        queue_name: &str,
        consumer_id: &str,
        min_idle_time: Duration,
    ) -> Result<Vec<(String, RequestSpec)>, UmbrustError> {
        self.claim_stale_tasks(queue_name, consumer_id, min_idle_time)
            .await
    }
}

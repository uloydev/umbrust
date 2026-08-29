#[inline]
pub fn compute_vector_distances_simd(
    target_vector: &[f32; 4],
    candidates: &[[f32; 4]],
    out_distances: &mut [f32],
) {
    assert_eq!(candidates.len(), out_distances.len());

    #[cfg(target_arch = "x86_64")]
    {
        if is_x86_feature_detected!("avx2") {
            unsafe {
                compute_avx2(target_vector, candidates, out_distances);
                return;
            }
        }
    }

    compute_scalar(target_vector, candidates, out_distances);
}

#[inline]
fn compute_scalar(target: &[f32; 4], candidates: &[[f32; 4]], out_distances: &mut [f32]) {
    for (cand, out) in candidates.iter().zip(out_distances.iter_mut()) {
        let d0 = (target[0] - cand[0]).abs();
        let d1 = (target[1] - cand[1]).abs();
        let d2 = (target[2] - cand[2]).abs();
        let d3 = (target[3] - cand[3]).abs();
        *out = (d0 + d1 + d2 + d3).clamp(0.0, 1.0);
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn compute_avx2(target: &[f32; 4], candidates: &[[f32; 4]], out_distances: &mut [f32]) {
    use std::arch::x86_64::*;

    let t_vec_128 = _mm_setr_ps(target[0], target[1], target[2], target[3]);
    let t_vec_256 = _mm256_set_m128(t_vec_128, t_vec_128);
    let abs_mask_256 = _mm256_castsi256_ps(_mm256_set1_epi32(0x7FFFFFFF));

    let zero_128 = _mm_setzero_ps();
    let one_128 = _mm_set1_ps(1.0);
    let abs_mask_128 = _mm_castsi128_ps(_mm_set1_epi32(0x7FFFFFFF));

    let mut i = 0;
    let len = candidates.len();

    // Process 2 candidates (8 x f32) per AVX2 vector iteration
    while i + 1 < len {
        let c_ptr = candidates[i].as_ptr();
        let c_vec = _mm256_loadu_ps(c_ptr);
        let diff = _mm256_sub_ps(t_vec_256, c_vec);
        let abs_diff = _mm256_and_ps(diff, abs_mask_256);

        // Sum components in lower 128 and upper 128
        let low = _mm256_castps256_ps128(abs_diff);
        let high = _mm256_extractf128_ps(abs_diff, 1);

        // Horizontal sum for low
        let shuf_l = _mm_movehdup_ps(low);
        let sums_l = _mm_add_ps(low, shuf_l);
        let shuf2_l = _mm_movehl_ps(sums_l, sums_l);
        let total_l = _mm_add_ss(sums_l, shuf2_l);
        let clamped_l = _mm_min_ss(_mm_max_ss(total_l, zero_128), one_128);
        out_distances[i] = _mm_cvtss_f32(clamped_l);

        // Horizontal sum for high
        let shuf_h = _mm_movehdup_ps(high);
        let sums_h = _mm_add_ps(high, shuf_h);
        let shuf2_h = _mm_movehl_ps(sums_h, sums_h);
        let total_h = _mm_add_ss(sums_h, shuf2_h);
        let clamped_h = _mm_min_ss(_mm_max_ss(total_h, zero_128), one_128);
        out_distances[i + 1] = _mm_cvtss_f32(clamped_h);

        i += 2;
    }

    // Trailing single element fallback via SSE
    if i < len {
        let c_vec = _mm_loadu_ps(candidates[i].as_ptr());
        let diff = _mm_sub_ps(t_vec_128, c_vec);
        let abs_diff = _mm_and_ps(diff, abs_mask_128);

        let shuf = _mm_movehdup_ps(abs_diff);
        let sums = _mm_add_ps(abs_diff, shuf);
        let shuf2 = _mm_movehl_ps(sums, sums);
        let total = _mm_add_ss(sums, shuf2);

        let clamped = _mm_min_ss(_mm_max_ss(total, zero_128), one_128);
        out_distances[i] = _mm_cvtss_f32(clamped);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simd_distance_accuracy() {
        let target = [0.0, 0.2, 0.1, 0.05];
        let candidates = vec![
            [0.0, 0.2, 0.1, 0.05],
            [0.5, 0.3, 0.2, 0.15],
            [1.0, 1.0, 1.0, 1.0],
        ];
        let mut distances = vec![0.0; candidates.len()];
        compute_vector_distances_simd(&target, &candidates, &mut distances);

        assert!((distances[0] - 0.0).abs() < 1e-5);
        assert!((distances[1] - 0.8).abs() < 1e-5);
        assert!((distances[2] - 1.0).abs() < 1e-5);
    }
}

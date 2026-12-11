//! Random numbers that belong to a thing, not to a position in a stream.
//!
//! A draw is keyed by what it is for: seed, future, home, purpose. Adding a year, a fix or a
//! thread therefore changes no other draw (common random numbers). Only integer arithmetic and
//! `+ - * /` are used, so the numbers are the same on every platform.

/// `SplitMix64` (Steele, Lea & Flood 2014, *Fast Splittable Pseudorandom Number Generators*,
/// OOPSLA), started from a key.
#[derive(Clone, Debug)]
pub struct Draw(u64);

impl Draw {
    /// The stream of one key.
    pub fn keyed(key: &[u64]) -> Draw {
        let mut state = 0x6772_6964_706C_616E;
        for part in key {
            state = mix(state ^ mix(part.wrapping_add(GAMMA)));
        }
        Draw(state)
    }

    /// Uniform in [0, 1).
    pub fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(GAMMA);
        (mix(self.0) >> 11) as f64 / (1_u64 << 53) as f64
    }

    /// Uniform in [from, to).
    pub fn within(&mut self, [from, to]: [f64; 2]) -> f64 {
        from + (to - from) * self.unit()
    }

    /// An index, each as likely as its weight.
    pub fn pick(&mut self, weights: &[f64]) -> usize {
        let mut left = self.unit() * weights.iter().sum::<f64>();
        for (index, weight) in weights.iter().enumerate() {
            left -= weight;
            if left < 0.0 {
                return index;
            }
        }
        weights.len().saturating_sub(1)
    }
}

const GAMMA: u64 = 0x9E37_79B9_7F4A_7C15;

fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_always_gives_the_same_numbers() {
        // Every published result rests on this: a key always gives the same numbers.
        let mut draw = Draw::keyed(&[1, 2, 3]);
        let first = [draw.unit(), draw.unit()];
        let mut again = Draw::keyed(&[1, 2, 3]);
        assert_eq!(first.map(f64::to_bits), [again.unit(), again.unit()].map(f64::to_bits));
        assert_ne!(first[0].to_bits(), Draw::keyed(&[1, 3, 2]).unit().to_bits());
    }

    #[test]
    fn uniform_and_weighted_draws_have_the_right_means() {
        let n = 20_000_u32;
        let mean = (0..n).map(|i| Draw::keyed(&[7, u64::from(i)]).unit()).sum::<f64>() / f64::from(n);
        assert!((mean - 0.5).abs() < 0.01, "{mean}");
        let mut draw = Draw::keyed(&[9]);
        let hits = (0..n).filter(|_| draw.pick(&[1.0, 3.0]) == 1).count() as f64 / f64::from(n);
        assert!((hits - 0.75).abs() < 0.01, "{hits}");
    }
}

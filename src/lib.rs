/// Simple sinc function decimator
/// ignition needed
#[derive(Debug, Clone)]
pub struct SincDecimator {
    coeffs: Vec<f32>,
    buffer: Vec<f32>,
    buffer_write_pos: usize,
    kernel_diameter: usize,
}

impl SincDecimator {
    pub fn new(oversampling: usize, kernel_diameter: usize) -> Self {
        let mut coeffs = vec![0.0; kernel_diameter];

        let a = (kernel_diameter / 2) as f32;

        let center = (kernel_diameter - 1) as f32 / 2.0; // 3.5 для diameter=8

        let cutoff = 0.5 / oversampling as f32;

        for i in 0..kernel_diameter {
            let x = i as f32 - center;

            coeffs[i] = Self::sinc(x * cutoff) * Self::window(x, a);
        }

        let sum: f32 = coeffs.iter().sum();
        for c in coeffs.iter_mut() {
            *c /= sum;
        }

        Self {
            coeffs,
            buffer: vec![0.0; kernel_diameter],
            kernel_diameter,
            buffer_write_pos: 0,
        }
    }

    /// Предоставляйте оверсемпленный сигнал этому методу.
    /// После подачи сюда нужного количества сэмплов,
    /// Вы можете достать при помощи метода get_output
    /// уже децимированный сигнал
    pub fn process_oversampled(&mut self, sample: f32) {
        self.buffer_write_pos = (self.buffer_write_pos + 1) % self.kernel_diameter;
        self.buffer[self.buffer_write_pos] = sample;
    }

    pub fn get_output(&self) -> f32 {
        self.coeffs
            .iter()
            .enumerate()
            .map(|(i, &c)| {
                // Доступ к буферу с учётом циклического сдвига:
                // i=0 → самый свежий сэмпл, i=1 → предыдущий, и т.д.
                let idx = (self.buffer_write_pos + self.kernel_diameter - i) % self.kernel_diameter;
                c * self.buffer[idx]
            })
            .sum()
    }

    fn sinc(x: f32) -> f32 {
        if x.abs() < 1e-9 {
            return 1.0; // Избегаем деления на ноль в центре ядра
        }
        let pi_x = std::f32::consts::PI * x;
        pi_x.sin() / pi_x
    }

    fn window(x: f32, a: f32) -> f32 {
        // a — это радиус ядра (kernel_size / 2)
        if x.abs() >= a {
            return 0.0;
        }
        Self::sinc(x / a)
    }

    #[cfg(debug_assertions)]
    pub fn check_coefficient_symmetry(&self) -> bool {
        let n = self.coeffs.len();
        for i in 0..n / 2 {
            if (self.coeffs[i] - self.coeffs[n - 1 - i]).abs() > 1e-6 {
                return false;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sinc_decimator_symmetry() {
        let dec = SincDecimator::new(4, 4);
        assert!(
            dec.check_coefficient_symmetry(),
            "Коэффициенты должны быть симметричны!"
        );
    }
}

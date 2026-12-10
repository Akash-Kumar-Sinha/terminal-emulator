use akssora_terminal_config::DesignTokens;

// INFO: Calibrated spring-physics interpolator for native tactile transitions and panel motion.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpringValue {
    pub value: f32,
    pub target: f32,
    pub velocity: f32,
    pub stiffness: f32,
    pub damping: f32,
}

impl SpringValue {
    pub fn new(initial: f32) -> Self {
        Self {
            value: initial,
            target: initial,
            velocity: 0.0,
            stiffness: DesignTokens::SPRING_TACTILE_STIFFNESS,
            damping: DesignTokens::SPRING_TACTILE_DAMPING,
        }
    }

    pub fn panel(initial: f32) -> Self {
        Self {
            value: initial,
            target: initial,
            velocity: 0.0,
            stiffness: DesignTokens::SPRING_PANEL_STIFFNESS,
            damping: DesignTokens::SPRING_PANEL_DAMPING,
        }
    }

    pub fn set_target(&mut self, target: f32) {
        self.target = target;
    }

    pub fn snap(&mut self, value: f32) {
        self.value = value;
        self.target = value;
        self.velocity = 0.0;
    }

    pub fn is_settled(&self) -> bool {
        (self.value - self.target).abs() < 0.05 && self.velocity.abs() < 0.05
    }

    // INFO: Advances spring simulation by dt seconds; returns true if still animating.
    pub fn step(&mut self, dt: f32) -> bool {
        if self.is_settled() {
            self.value = self.target;
            self.velocity = 0.0;
            return false;
        }
        let dt_clamped = dt.clamp(0.001, 0.033);
        let displacement = self.value - self.target;
        let force = -self.stiffness * displacement - self.damping * self.velocity;
        self.velocity += force * dt_clamped;
        self.value += self.velocity * dt_clamped;

        if self.is_settled() {
            self.value = self.target;
            self.velocity = 0.0;
            false
        } else {
            true
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_spring_converges_and_settles() {
        let mut spring = SpringValue::panel(0.0);
        spring.set_target(240.0);
        let mut steps = 0;
        while spring.step(1.0 / 60.0) && steps < 300 {
            steps += 1;
        }
        assert!(spring.is_settled());
        assert_eq!(spring.value, 240.0);
        assert!(steps > 5 && steps < 200);
    }
}

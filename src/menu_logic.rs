/// Hit test in logical pixels. The button occupies [16, 80) on both axes.
pub fn hit_button(x: f32, y: f32) -> bool {
    (16.0..80.0).contains(&x) && (16.0..80.0).contains(&y)
}

#[cfg(test)]
mod tests {
    use super::hit_button;

    #[test]
    fn bounds_are_half_open() {
        assert!(hit_button(16.0, 16.0));
        assert!(hit_button(79.99, 79.99));
        assert!(!hit_button(15.99, 16.0));
        assert!(!hit_button(16.0, 80.0));
        assert!(!hit_button(80.0, 16.0));
        assert!(!hit_button(f32::NAN, 20.0));
    }
}

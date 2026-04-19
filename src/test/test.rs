mod test {
    use crate::str_u16;
    use crate::stripper::stripper::strip_u8;
    use crate::stripper::stripper::strip_u16;

    #[test]
    fn test_strip_u8() {
    }

    #[test]
    fn test_strip_u16() {
        let vec_u16: Vec<Vec<u16>> = vec![
            str_u16!("Unnecessary WString")
        ];
        strip_u16("Sandbox.exe", "Sandbox_stripped.exe", vec_u16.as_slice());
    }
}


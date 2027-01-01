//! Deterministic property-based tests powered by `veritest`.

#[cfg(all(feature = "both_endian", feature = "integer_impls"))]
mod core_integers {
    use simple_endian::{BigEndian, LittleEndian, SpecificEndian};
    use veritest::property;

    fn assert_int_roundtrip<T>(x: T)
    where
        T: SpecificEndian<T> + Copy + PartialEq + core::fmt::Debug,
    {
        let be = BigEndian::from(x);
        let le = LittleEndian::from(x);

        assert_eq!(be.to_native(), x);
        assert_eq!(le.to_native(), x);
        assert_eq!(SpecificEndian::from_big_endian(&x.to_big_endian()), x);
        assert_eq!(SpecificEndian::from_little_endian(&x.to_little_endian()), x);
    }

    #[property(cases = 256, seed = 0x5149_1E00)]
    fn roundtrip_unsigned_integers(a: u16, b: u32, c: u64, d: u128) {
        assert_int_roundtrip(a);
        assert_int_roundtrip(b);
        assert_int_roundtrip(c);
        assert_int_roundtrip(d);

        assert_eq!(BigEndian::from(a).to_bits().to_ne_bytes(), a.to_be_bytes());
        assert_eq!(
            LittleEndian::from(a).to_bits().to_ne_bytes(),
            a.to_le_bytes()
        );
        assert_eq!(BigEndian::from(b).to_bits().to_ne_bytes(), b.to_be_bytes());
        assert_eq!(
            LittleEndian::from(b).to_bits().to_ne_bytes(),
            b.to_le_bytes()
        );
        assert_eq!(BigEndian::from(c).to_bits().to_ne_bytes(), c.to_be_bytes());
        assert_eq!(
            LittleEndian::from(c).to_bits().to_ne_bytes(),
            c.to_le_bytes()
        );
        assert_eq!(BigEndian::from(d).to_bits().to_ne_bytes(), d.to_be_bytes());
        assert_eq!(
            LittleEndian::from(d).to_bits().to_ne_bytes(),
            d.to_le_bytes()
        );
    }

    #[property(cases = 256, seed = 0x5149_1E03)]
    fn roundtrip_signed_integers(a: i16, b: i32, c: i64, d: i128) {
        assert_int_roundtrip(a);
        assert_int_roundtrip(b);
        assert_int_roundtrip(c);
        assert_int_roundtrip(d);

        assert_eq!(BigEndian::from(a).to_bits().to_ne_bytes(), a.to_be_bytes());
        assert_eq!(
            LittleEndian::from(a).to_bits().to_ne_bytes(),
            a.to_le_bytes()
        );
        assert_eq!(BigEndian::from(b).to_bits().to_ne_bytes(), b.to_be_bytes());
        assert_eq!(
            LittleEndian::from(b).to_bits().to_ne_bytes(),
            b.to_le_bytes()
        );
        assert_eq!(BigEndian::from(c).to_bits().to_ne_bytes(), c.to_be_bytes());
        assert_eq!(
            LittleEndian::from(c).to_bits().to_ne_bytes(),
            c.to_le_bytes()
        );
        assert_eq!(BigEndian::from(d).to_bits().to_ne_bytes(), d.to_be_bytes());
        assert_eq!(
            LittleEndian::from(d).to_bits().to_ne_bytes(),
            d.to_le_bytes()
        );
    }

    #[property(cases = 256, seed = 0x5149_1E01)]
    fn roundtrip_tuple(a: u16, b: i32, c: u64) {
        let t = (a, b, c);
        assert_eq!(BigEndian::from(t).to_native(), t);
        assert_eq!(LittleEndian::from(t).to_native(), t);
    }

    #[property(cases = 128, seed = 0x5149_1E02)]
    fn roundtrip_array_elements(xs: [u32; 4]) {
        let be = xs.map(BigEndian::from);
        let le = xs.map(LittleEndian::from);
        assert_eq!(be.map(|v| v.to_native()), xs);
        assert_eq!(le.map(|v| v.to_native()), xs);
        for (i, x) in xs.iter().enumerate() {
            assert_eq!(be[i].to_bits().to_ne_bytes(), x.to_be_bytes());
            assert_eq!(le[i].to_bits().to_ne_bytes(), x.to_le_bytes());
        }
    }
}

#[cfg(all(feature = "both_endian", feature = "float_impls"))]
mod core_floats {
    use simple_endian::{BigEndian, LittleEndian};
    use veritest::property;

    #[property(cases = 256, seed = 0x5149_F100)]
    fn roundtrip_f32_bits(x: f32) {
        let be = BigEndian::from(x);
        let le = LittleEndian::from(x);
        assert_eq!(be.to_native().to_bits(), x.to_bits());
        assert_eq!(le.to_native().to_bits(), x.to_bits());
        assert_eq!(be.to_bits().to_bits().to_ne_bytes(), x.to_be_bytes());
        assert_eq!(le.to_bits().to_bits().to_ne_bytes(), x.to_le_bytes());
    }

    #[property(cases = 256, seed = 0x5149_F101)]
    fn roundtrip_f64_bits(x: f64) {
        let be = BigEndian::from(x);
        let le = LittleEndian::from(x);
        assert_eq!(be.to_native().to_bits(), x.to_bits());
        assert_eq!(le.to_native().to_bits(), x.to_bits());
        assert_eq!(be.to_bits().to_bits().to_ne_bytes(), x.to_be_bytes());
        assert_eq!(le.to_bits().to_bits().to_ne_bytes(), x.to_le_bytes());
    }
}

#[cfg(all(
    feature = "both_endian",
    feature = "integer_impls",
    feature = "math_ops"
))]
mod math_homomorphism {
    use simple_endian::{BigEndian, LittleEndian};
    use veritest::property;

    #[property(cases = 256, seed = 0x5149_2001)]
    fn add_sub_mul_div_u64(a: u64, b: u64) {
        if let Some(sum) = a.checked_add(b) {
            assert_eq!((BigEndian::from(a) + BigEndian::from(b)).to_native(), sum);
            assert_eq!(
                (LittleEndian::from(a) + LittleEndian::from(b)).to_native(),
                sum
            );
            let mut be = BigEndian::from(a);
            be += BigEndian::from(b);
            assert_eq!(be.to_native(), sum);
            let mut le = LittleEndian::from(a);
            le += LittleEndian::from(b);
            assert_eq!(le.to_native(), sum);
        }

        if let Some(diff) = a.checked_sub(b) {
            assert_eq!((BigEndian::from(a) - BigEndian::from(b)).to_native(), diff);
            assert_eq!(
                (LittleEndian::from(a) - LittleEndian::from(b)).to_native(),
                diff
            );
            let mut be = BigEndian::from(a);
            be -= BigEndian::from(b);
            assert_eq!(be.to_native(), diff);
            let mut le = LittleEndian::from(a);
            le -= LittleEndian::from(b);
            assert_eq!(le.to_native(), diff);
        }

        if let Some(prod) = a.checked_mul(b) {
            assert_eq!((BigEndian::from(a) * BigEndian::from(b)).to_native(), prod);
            assert_eq!(
                (LittleEndian::from(a) * LittleEndian::from(b)).to_native(),
                prod
            );
            let mut be = BigEndian::from(a);
            be *= BigEndian::from(b);
            assert_eq!(be.to_native(), prod);
            let mut le = LittleEndian::from(a);
            le *= LittleEndian::from(b);
            assert_eq!(le.to_native(), prod);
        }

        if let Some(quot) = a.checked_div(b) {
            assert_eq!((BigEndian::from(a) / BigEndian::from(b)).to_native(), quot);
            assert_eq!(
                (LittleEndian::from(a) / LittleEndian::from(b)).to_native(),
                quot
            );
            let mut be = BigEndian::from(a);
            be /= BigEndian::from(b);
            assert_eq!(be.to_native(), quot);
            let mut le = LittleEndian::from(a);
            le /= LittleEndian::from(b);
            assert_eq!(le.to_native(), quot);
        }
    }

    #[property(cases = 256, seed = 0x5149_2002)]
    fn add_sub_mul_div_i64(a: i64, b: i64) {
        if let Some(sum) = a.checked_add(b) {
            assert_eq!((BigEndian::from(a) + BigEndian::from(b)).to_native(), sum);
            assert_eq!(
                (LittleEndian::from(a) + LittleEndian::from(b)).to_native(),
                sum
            );
        }

        if let Some(diff) = a.checked_sub(b) {
            assert_eq!((BigEndian::from(a) - BigEndian::from(b)).to_native(), diff);
            assert_eq!(
                (LittleEndian::from(a) - LittleEndian::from(b)).to_native(),
                diff
            );
        }

        if let Some(prod) = a.checked_mul(b) {
            assert_eq!((BigEndian::from(a) * BigEndian::from(b)).to_native(), prod);
            assert_eq!(
                (LittleEndian::from(a) * LittleEndian::from(b)).to_native(),
                prod
            );
        }

        if let Some(quot) = a.checked_div(b) {
            assert_eq!((BigEndian::from(a) / BigEndian::from(b)).to_native(), quot);
            assert_eq!(
                (LittleEndian::from(a) / LittleEndian::from(b)).to_native(),
                quot
            );
        }
    }
}

#[cfg(all(
    feature = "both_endian",
    feature = "integer_impls",
    feature = "bitwise"
))]
mod bitwise_homomorphism {
    use simple_endian::{BigEndian, LittleEndian};
    use veritest::property;

    #[property(cases = 256, seed = 0x5149_3001)]
    fn bitwise_ops_u64(a: u64, b: u64) {
        let be_a = BigEndian::from(a);
        let be_b = BigEndian::from(b);
        let le_a = LittleEndian::from(a);
        let le_b = LittleEndian::from(b);

        assert_eq!((be_a & be_b).to_native(), a & b);
        assert_eq!((be_a | be_b).to_native(), a | b);
        assert_eq!((be_a ^ be_b).to_native(), a ^ b);
        assert_eq!((!be_a).to_native(), !a);

        assert_eq!((le_a & le_b).to_native(), a & b);
        assert_eq!((le_a | le_b).to_native(), a | b);
        assert_eq!((le_a ^ le_b).to_native(), a ^ b);
        assert_eq!((!le_a).to_native(), !a);
    }
}

#[cfg(all(
    feature = "both_endian",
    feature = "integer_impls",
    feature = "shift_ops"
))]
mod shift_homomorphism {
    use simple_endian::{BigEndian, LittleEndian};
    use veritest::{InRangeU, property};

    #[property(cases = 256, seed = 0x5149_4001)]
    fn shift_ops_u64(a: u64, s: InRangeU<0, 63>) {
        let sh = s.get();
        let be_a = BigEndian::from(a);
        let be_s = BigEndian::from(sh);
        let le_a = LittleEndian::from(a);
        let le_s = LittleEndian::from(sh);

        assert_eq!((be_a << be_s).to_native(), a << sh);
        assert_eq!((be_a >> be_s).to_native(), a >> sh);
        assert_eq!((le_a << le_s).to_native(), a << sh);
        assert_eq!((le_a >> le_s).to_native(), a >> sh);

        let mut mbe = be_a;
        mbe <<= be_s;
        assert_eq!(mbe.to_native(), a << sh);
        let mut mbe = be_a;
        mbe >>= be_s;
        assert_eq!(mbe.to_native(), a >> sh);

        let mut mle = le_a;
        mle <<= le_s;
        assert_eq!(mle.to_native(), a << sh);
        let mut mle = le_a;
        mle >>= le_s;
        assert_eq!(mle.to_native(), a >> sh);
    }
}

#[cfg(all(
    feature = "both_endian",
    feature = "integer_impls",
    feature = "neg_ops"
))]
mod neg_homomorphism {
    use simple_endian::{BigEndian, LittleEndian};
    use veritest::{assume, property};

    #[property(cases = 256, seed = 0x5149_5001)]
    fn neg_i64(a: i64) {
        assume!(a != i64::MIN);
        assert_eq!((-BigEndian::from(a)).to_native(), -a);
        assert_eq!((-LittleEndian::from(a)).to_native(), -a);
    }

    #[cfg(feature = "float_impls")]
    #[property(cases = 256, seed = 0x5149_5002)]
    fn neg_f64_bits(a: f64) {
        assert_eq!((-BigEndian::from(a)).to_native().to_bits(), (-a).to_bits());
        assert_eq!(
            (-LittleEndian::from(a)).to_native().to_bits(),
            (-a).to_bits()
        );
    }
}

#[cfg(all(
    feature = "both_endian",
    feature = "integer_impls",
    feature = "comparisons"
))]
mod comparison_homomorphism {
    use simple_endian::{BigEndian, LittleEndian};
    use veritest::property;

    #[property(cases = 256, seed = 0x5149_6001)]
    fn ord_i64(a: i64, b: i64) {
        let be_a = BigEndian::from(a);
        let be_b = BigEndian::from(b);
        let le_a = LittleEndian::from(a);
        let le_b = LittleEndian::from(b);

        assert_eq!(be_a.cmp(&be_b), a.cmp(&b));
        assert_eq!(be_a.partial_cmp(&be_b), a.partial_cmp(&b));
        assert_eq!(le_a.cmp(&le_b), a.cmp(&b));
        assert_eq!(le_a.partial_cmp(&le_b), a.partial_cmp(&b));
    }

    #[cfg(feature = "float_impls")]
    #[property(cases = 256, seed = 0x5149_6002)]
    fn partial_ord_f32_and_f64(a: f32, b: f32, c: f64, d: f64) {
        assert_eq!(
            BigEndian::from(a).partial_cmp(&BigEndian::from(b)),
            a.partial_cmp(&b)
        );
        assert_eq!(
            LittleEndian::from(a).partial_cmp(&LittleEndian::from(b)),
            a.partial_cmp(&b)
        );
        assert_eq!(
            BigEndian::from(c).partial_cmp(&BigEndian::from(d)),
            c.partial_cmp(&d)
        );
        assert_eq!(
            LittleEndian::from(c).partial_cmp(&LittleEndian::from(d)),
            c.partial_cmp(&d)
        );
    }
}

#[cfg(all(
    feature = "both_endian",
    feature = "integer_impls",
    feature = "nonzero"
))]
mod nonzero_props {
    use core::num::{
        NonZeroI16, NonZeroI32, NonZeroI64, NonZeroI128, NonZeroU16, NonZeroU32, NonZeroU64,
        NonZeroU128,
    };
    use simple_endian::{BigEndian, LittleEndian};
    use veritest::property;

    #[property(cases = 128, seed = 0x5149_7001)]
    fn roundtrip_nonzero_unsigned(a: NonZeroU16, b: NonZeroU32, c: NonZeroU64, d: NonZeroU128) {
        assert_eq!(BigEndian::from(a).to_native(), a);
        assert_eq!(LittleEndian::from(a).to_native(), a);
        assert_eq!(BigEndian::from(b).to_native(), b);
        assert_eq!(LittleEndian::from(b).to_native(), b);
        assert_eq!(BigEndian::from(c).to_native(), c);
        assert_eq!(LittleEndian::from(c).to_native(), c);
        assert_eq!(BigEndian::from(d).to_native(), d);
        assert_eq!(LittleEndian::from(d).to_native(), d);
    }

    #[property(cases = 128, seed = 0x5149_7002)]
    fn roundtrip_nonzero_signed(a: NonZeroI16, b: NonZeroI32, c: NonZeroI64, d: NonZeroI128) {
        assert_eq!(BigEndian::from(a).to_native(), a);
        assert_eq!(LittleEndian::from(a).to_native(), a);
        assert_eq!(BigEndian::from(b).to_native(), b);
        assert_eq!(LittleEndian::from(b).to_native(), b);
        assert_eq!(BigEndian::from(c).to_native(), c);
        assert_eq!(LittleEndian::from(c).to_native(), c);
        assert_eq!(BigEndian::from(d).to_native(), d);
        assert_eq!(LittleEndian::from(d).to_native(), d);
    }
}

#[cfg(all(
    feature = "both_endian",
    feature = "integer_impls",
    feature = "wrapping"
))]
mod wrapping_props {
    use core::num::Wrapping;
    use simple_endian::{BigEndian, LittleEndian};
    use veritest::property;

    #[property(cases = 256, seed = 0x5149_8001)]
    fn roundtrip_wrapping_u32_and_i64(a: u32, b: i64) {
        let wa = Wrapping(a);
        let wb = Wrapping(b);
        assert_eq!(BigEndian::from(wa).to_native(), wa);
        assert_eq!(LittleEndian::from(wa).to_native(), wa);
        assert_eq!(BigEndian::from(wb).to_native(), wb);
        assert_eq!(LittleEndian::from(wb).to_native(), wb);
    }
}

#[cfg(all(
    feature = "text_utf8",
    feature = "text_utf16",
    feature = "text_utf32",
    feature = "text_fixed"
))]
mod text_props {
    use simple_endian::{
        FixedUtf8NullPadded, FixedUtf8SpacePadded, FixedUtf16BeCodeUnits, FixedUtf16BeNullPadded,
        FixedUtf16BePacked, FixedUtf16BeSpacePadded, FixedUtf16LeCodeUnits, FixedUtf16LeNullPadded,
        FixedUtf16LePacked, FixedUtf16LeSpacePadded, FixedUtf32BeCodeUnits, FixedUtf32BeNullPadded,
        FixedUtf32BePacked, FixedUtf32BeSpacePadded, FixedUtf32LeCodeUnits, FixedUtf32LeNullPadded,
        FixedUtf32LePacked, FixedUtf32LeSpacePadded, SpecificEndianOwned, Utf16StringBE,
        Utf16StringLE, Utf32StringBE, Utf32StringLE,
    };
    use veritest::{UnicodeString, property};

    fn truncate_utf8_bytes(s: &str, max_bytes: usize) -> &str {
        let mut end = 0;
        for (i, ch) in s.char_indices() {
            let next = i + ch.len_utf8();
            if next > max_bytes {
                break;
            }
            end = next;
        }
        &s[..end]
    }

    fn truncate_utf16_units(s: &str, max_units: usize) -> &str {
        let mut end = 0;
        let mut units = 0;
        for (i, ch) in s.char_indices() {
            let need = ch.len_utf16();
            if units + need > max_units {
                break;
            }
            units += need;
            end = i + ch.len_utf8();
        }
        &s[..end]
    }

    fn truncate_chars(s: &str, max_chars: usize) -> &str {
        match s.char_indices().nth(max_chars) {
            Some((idx, _)) => &s[..idx],
            None => s,
        }
    }

    fn fixed_6_utf16_string(seed_chars: [u8; 6]) -> String {
        let mut out = String::with_capacity(6);
        for b in seed_chars {
            // Mix ASCII, Latin-1, and CJK/BMP scalars so every char is 1 UTF-16 code unit.
            let ch = match b % 4 {
                0 => (b' ' + (b % 95)) as char,
                1 => char::from_u32(0x00A1 + (b as u32 % 90)).unwrap(),
                2 => char::from_u32(0x03B1 + (b as u32 % 25)).unwrap(),
                _ => char::from_u32(0x4E00 + (b as u32 % 64)).unwrap(),
            };
            out.push(ch);
        }
        out
    }

    #[property(cases = 256, seed = 0x5149_9001)]
    fn utf16_and_utf32_owned_roundtrip(input: UnicodeString) {
        let s = input.0.as_str();
        let expected_u16: Vec<u16> = s.encode_utf16().collect();

        let u16_be = Utf16StringBE::from(s);
        let u16_le = Utf16StringLE::from(s);
        assert_eq!(
            u16_be.iter().map(|cu| cu.to_native()).collect::<Vec<_>>(),
            expected_u16
        );
        assert_eq!(
            u16_le.iter().map(|cu| cu.to_native()).collect::<Vec<_>>(),
            expected_u16
        );
        assert_eq!(String::try_from(&u16_be).unwrap(), s);
        assert_eq!(String::try_from(&u16_le).unwrap(), s);
        assert_eq!(String::try_from(&u16_be.to_little_endian()).unwrap(), s);
        assert_eq!(String::try_from(&u16_le.to_big_endian()).unwrap(), s);

        let u32_be = Utf32StringBE::from(s);
        let u32_le = Utf32StringLE::from(s);
        assert_eq!(String::try_from(&u32_be).unwrap(), s);
        assert_eq!(String::try_from(&u32_le).unwrap(), s);
        assert_eq!(String::try_from(&u32_be.to_little_endian()).unwrap(), s);
        assert_eq!(String::try_from(&u32_le.to_big_endian()).unwrap(), s);
    }

    #[property(cases = 256, seed = 0x5149_9002)]
    fn fixed_utf8_padded_semantics_and_capacity(input: UnicodeString) {
        let s = input.0.as_str();
        if s.len() > 16 {
            assert!(FixedUtf8NullPadded::<16>::try_from(s).is_err());
            assert!(FixedUtf8SpacePadded::<16>::try_from(s).is_err());
        }

        let fit = truncate_utf8_bytes(s, 16);
        let nul = FixedUtf8NullPadded::<16>::try_from(fit).unwrap();
        let sp = FixedUtf8SpacePadded::<16>::try_from(fit).unwrap();
        assert_eq!(String::try_from(&nul).unwrap(), fit.trim_end_matches('\0'));
        assert_eq!(String::try_from(&sp).unwrap(), fit.trim_end_matches(' '));
    }

    #[property(cases = 256, seed = 0x5149_9003)]
    fn fixed_utf16_padded_roundtrip_and_capacity(input: UnicodeString) {
        let s = input.0.as_str();
        if s.encode_utf16().count() > 12 {
            assert!(FixedUtf16BeNullPadded::<12>::try_from(s).is_err());
            assert!(FixedUtf16LeNullPadded::<12>::try_from(s).is_err());
            assert!(FixedUtf16BeSpacePadded::<12>::try_from(s).is_err());
            assert!(FixedUtf16LeSpacePadded::<12>::try_from(s).is_err());
        }

        let fit = truncate_utf16_units(s, 12);
        let expected_nul = fit.split('\0').next().unwrap_or("");
        let expected_sp = fit.trim_end_matches(' ');

        let be_nul = FixedUtf16BeNullPadded::<12>::try_from(fit).unwrap();
        let le_nul = FixedUtf16LeNullPadded::<12>::try_from(fit).unwrap();
        let be_sp = FixedUtf16BeSpacePadded::<12>::try_from(fit).unwrap();
        let le_sp = FixedUtf16LeSpacePadded::<12>::try_from(fit).unwrap();

        assert_eq!(String::try_from(&be_nul).unwrap(), expected_nul);
        assert_eq!(String::try_from(&le_nul).unwrap(), expected_nul);
        assert_eq!(String::try_from(&be_sp).unwrap(), expected_sp);
        assert_eq!(String::try_from(&le_sp).unwrap(), expected_sp);

        // Cross-endian SpecificEndianOwned conversions preserve decoded code units.
        let be_from_le: FixedUtf16BeCodeUnits<12> = le_nul.0.to_big_endian();
        let le_from_be: FixedUtf16LeCodeUnits<12> = be_nul.0.to_little_endian();
        assert_eq!(
            String::try_from(&FixedUtf16BeNullPadded(be_from_le)).unwrap(),
            expected_nul
        );
        assert_eq!(
            String::try_from(&FixedUtf16LeNullPadded(le_from_be)).unwrap(),
            expected_nul
        );

        #[cfg(feature = "io")]
        {
            use simple_endian::write_specific;
            let mut expected_be = Vec::with_capacity(24);
            let mut expected_le = Vec::with_capacity(24);
            for cu in fit.encode_utf16() {
                expected_be.extend_from_slice(&cu.to_be_bytes());
                expected_le.extend_from_slice(&cu.to_le_bytes());
            }
            expected_be.resize(24, 0);
            expected_le.resize(24, 0);

            let mut out_be = Vec::new();
            let mut out_le = Vec::new();
            write_specific(&mut out_be, &be_nul).unwrap();
            write_specific(&mut out_le, &le_nul).unwrap();
            assert_eq!(out_be, expected_be);
            assert_eq!(out_le, expected_le);
        }
    }

    #[property(cases = 128, seed = 0x5149_9004)]
    fn fixed_utf16_packed_and_raw_units(raw: [u8; 6]) {
        let s = fixed_6_utf16_string(raw);
        let be = FixedUtf16BePacked::<6>::try_from(s.as_str()).unwrap();
        let le = FixedUtf16LePacked::<6>::try_from(s.as_str()).unwrap();
        assert_eq!(String::try_from(&be).unwrap(), s);
        assert_eq!(String::try_from(&le).unwrap(), s);

        let units: Vec<u16> = s.encode_utf16().collect();
        let be_raw = FixedUtf16BeCodeUnits::<6>::try_from(units.as_slice()).unwrap();
        let le_raw = FixedUtf16LeCodeUnits::<6>::try_from(units.as_slice()).unwrap();
        assert_eq!(String::try_from(&be_raw).unwrap(), s);
        assert_eq!(String::try_from(&le_raw).unwrap(), s);
    }

    #[property(cases = 256, seed = 0x5149_9005)]
    fn fixed_utf32_padded_roundtrip_and_capacity(input: UnicodeString) {
        let s = input.0.as_str();
        if s.chars().count() > 12 {
            assert!(FixedUtf32BeNullPadded::<12>::try_from(s).is_err());
            assert!(FixedUtf32LeNullPadded::<12>::try_from(s).is_err());
            assert!(FixedUtf32BeSpacePadded::<12>::try_from(s).is_err());
            assert!(FixedUtf32LeSpacePadded::<12>::try_from(s).is_err());
        }

        let fit = truncate_chars(s, 12);
        let expected_nul = fit.split('\0').next().unwrap_or("");
        let expected_sp = fit.trim_end_matches(' ');

        let be_nul = FixedUtf32BeNullPadded::<12>::try_from(fit).unwrap();
        let le_nul = FixedUtf32LeNullPadded::<12>::try_from(fit).unwrap();
        let be_sp = FixedUtf32BeSpacePadded::<12>::try_from(fit).unwrap();
        let le_sp = FixedUtf32LeSpacePadded::<12>::try_from(fit).unwrap();

        assert_eq!(String::try_from(&be_nul).unwrap(), expected_nul);
        assert_eq!(String::try_from(&le_nul).unwrap(), expected_nul);
        assert_eq!(String::try_from(&be_sp).unwrap(), expected_sp);
        assert_eq!(String::try_from(&le_sp).unwrap(), expected_sp);

        let be_from_le: FixedUtf32BeCodeUnits<12> = le_nul.0.to_big_endian();
        let le_from_be: FixedUtf32LeCodeUnits<12> = be_nul.0.to_little_endian();
        assert_eq!(
            String::try_from(&FixedUtf32BeNullPadded(be_from_le)).unwrap(),
            expected_nul
        );
        assert_eq!(
            String::try_from(&FixedUtf32LeNullPadded(le_from_be)).unwrap(),
            expected_nul
        );

        #[cfg(feature = "io")]
        {
            use simple_endian::write_specific;
            let mut expected_be = Vec::with_capacity(48);
            let mut expected_le = Vec::with_capacity(48);
            for ch in fit.chars() {
                expected_be.extend_from_slice(&(ch as u32).to_be_bytes());
                expected_le.extend_from_slice(&(ch as u32).to_le_bytes());
            }
            expected_be.resize(48, 0);
            expected_le.resize(48, 0);

            let mut out_be = Vec::new();
            let mut out_le = Vec::new();
            write_specific(&mut out_be, &be_nul).unwrap();
            write_specific(&mut out_le, &le_nul).unwrap();
            assert_eq!(out_be, expected_be);
            assert_eq!(out_le, expected_le);
        }
    }

    #[property(cases = 128, seed = 0x5149_9006)]
    fn fixed_utf32_packed_and_raw_units(raw: [u8; 6]) {
        let s = fixed_6_utf16_string(raw);
        let be = FixedUtf32BePacked::<6>::try_from(s.as_str()).unwrap();
        let le = FixedUtf32LePacked::<6>::try_from(s.as_str()).unwrap();
        assert_eq!(String::try_from(&be).unwrap(), s);
        assert_eq!(String::try_from(&le).unwrap(), s);

        let units: Vec<u32> = s.chars().map(|c| c as u32).collect();
        let be_raw = FixedUtf32BeCodeUnits::<6>::try_from(units.as_slice()).unwrap();
        let le_raw = FixedUtf32LeCodeUnits::<6>::try_from(units.as_slice()).unwrap();
        assert_eq!(String::try_from(&be_raw).unwrap(), s);
        assert_eq!(String::try_from(&le_raw).unwrap(), s);
    }
}

#[cfg(all(
    feature = "both_endian",
    feature = "integer_impls",
    feature = "float_impls",
    feature = "byte_impls",
    feature = "derive",
    feature = "io-std",
    feature = "text_all"
))]
mod derive_io_props {
    use simple_endian::{Endianize, read_specific, write_specific};
    use std::io::Cursor;
    use std::mem::ManuallyDrop;
    use veritest::{Arbitrary, UnicodeString, property};

    #[derive(Endianize)]
    #[endian(be)]
    #[repr(C)]
    #[allow(dead_code)]
    struct Packet {
        id: u32,
        seq: u16,
        score: f64,

        #[text(utf16, units = 8, pad = "space")]
        title: String,
    }

    fn truncate_utf16_units(s: &str, max_units: usize) -> &str {
        let mut end = 0;
        let mut units = 0;
        for (i, ch) in s.char_indices() {
            let need = ch.len_utf16();
            if units + need > max_units {
                break;
            }
            units += need;
            end = i + ch.len_utf8();
        }
        &s[..end]
    }

    #[property(cases = 128, seed = 0x5149_A001)]
    fn derived_struct_io_roundtrip(id: u32, seq: u16, score: f64, title: UnicodeString) {
        let fit = truncate_utf16_units(&title.0, 8);
        let pkt = PacketWire {
            id: id.into(),
            seq: seq.into(),
            score: score.into(),
            title: fit.try_into().unwrap(),
        };

        let mut buf = Vec::new();
        write_specific(&mut buf, &pkt).unwrap();

        let mut cur = Cursor::new(buf);
        let out: PacketWire = read_specific(&mut cur).unwrap();

        assert_eq!(out.id.to_native(), id);
        assert_eq!(out.seq.to_native(), seq);
        assert_eq!(out.score.to_native().to_bits(), score.to_bits());
        assert_eq!(
            String::try_from(&out.title).unwrap(),
            fit.trim_end_matches(' ')
        );
    }

    #[derive(Endianize)]
    #[endian(be)]
    #[repr(u8)]
    #[allow(dead_code)]
    enum Msg {
        Ping = 1,
        Data { x: u16, y: u32 } = 2,
        Pair(f32, u64) = 3,
    }

    #[derive(Clone, Debug, Arbitrary)]
    enum MsgInput {
        Ping,
        Data { x: u16, y: u32 },
        Pair(f32, u64),
    }

    #[property(cases = 128, seed = 0x5149_A002)]
    fn derived_enum_io_roundtrip(input: MsgInput) {
        let wire = match input {
            MsgInput::Ping => MsgWire {
                tag: 1u8.into(),
                payload: MsgWirePayload { _unused: [] },
            },
            MsgInput::Data { x, y } => MsgWire {
                tag: 2u8.into(),
                payload: MsgWirePayload {
                    Data: ManuallyDrop::new(MsgWirePayload_Data {
                        x: x.into(),
                        y: y.into(),
                    }),
                },
            },
            MsgInput::Pair(a, b) => MsgWire {
                tag: 3u8.into(),
                payload: MsgWirePayload {
                    Pair: ManuallyDrop::new(MsgWirePayload_Pair(a.into(), b.into())),
                },
            },
        };

        let mut buf = Vec::new();
        write_specific(&mut buf, &wire).unwrap();

        let mut cur = Cursor::new(buf);
        let out: MsgWire = read_specific(&mut cur).unwrap();
        assert_eq!(out.tag, wire.tag);

        // SAFETY: `tag` selects the active union field written above.
        unsafe {
            match input {
                MsgInput::Ping => assert_eq!(out.tag, 1u8.into()),
                MsgInput::Data { x, y } => {
                    assert_eq!(out.payload.Data.x.to_native(), x);
                    assert_eq!(out.payload.Data.y.to_native(), y);
                }
                MsgInput::Pair(a, b) => {
                    assert_eq!(out.payload.Pair.0.to_native().to_bits(), a.to_bits());
                    assert_eq!(out.payload.Pair.1.to_native(), b);
                }
            }
        }
    }
}

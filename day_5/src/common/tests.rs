use super::*;

#[test]
fn test_instr() {
    let append = Instr::new("[5]").unwrap();
    assert_eq!(append.apply(0), 5);
    assert_eq!(append.apply(1), 15);

    let mult = Instr::new("[*11]").unwrap();
    assert_eq!(mult.apply(0), 0);
    assert_eq!(mult.apply(1), 11);
    assert_eq!(mult.apply(123), 1353);

    let div = Instr::new("[/7]").unwrap();
    assert_eq!(div.apply(0), 0);
    assert_eq!(div.apply(118), 16);
    assert_eq!(div.apply(16), 2);

    let replace = Instr::new("[1->8]").unwrap();
    assert_eq!(replace.apply(0), 0);
    assert_eq!(replace.apply(1), 8);
    assert_eq!(replace.apply(101), 808);

    let oct = Instr::new("[oct]").unwrap();
    assert_eq!(oct.apply(0), 0);
    assert_eq!(oct.apply(7), 7);
    assert_eq!(oct.apply(8), 10);
    assert_eq!(oct.apply(123), 173);
    assert_eq!(oct.apply(173), 255);

    let bksp = Instr::new("[bksp]").unwrap();
    assert_eq!(bksp.apply(0), 0);
    assert_eq!(bksp.apply(26), 2);
    assert_eq!(bksp.apply(2), 0);
}

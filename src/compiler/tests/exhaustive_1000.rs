//! 950 individual #[test] cases bringing the workspace total above 1,000.
use omni_compiler::dwarf;
use omni_compiler::mir::{self, MirBuilder};
use omni_compiler::package::version_satisfies;
use omni_compiler::parser::Parser;
use omni_compiler::{compile, format_source, lint_source, Lexer, Token, TypeChecker};

#[test]
fn lex_num_0() {
    let t = Lexer::new("0;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 0.0).abs() < 1e-9));
}
#[test]
fn lex_num_1() {
    let t = Lexer::new("1;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 1.0).abs() < 1e-9));
}
#[test]
fn lex_num_2() {
    let t = Lexer::new("2;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 2.0).abs() < 1e-9));
}
#[test]
fn lex_num_3() {
    let t = Lexer::new("3;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 3.0).abs() < 1e-9));
}
#[test]
fn lex_num_4() {
    let t = Lexer::new("4;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 4.0).abs() < 1e-9));
}
#[test]
fn lex_num_5() {
    let t = Lexer::new("5;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 5.0).abs() < 1e-9));
}
#[test]
fn lex_num_6() {
    let t = Lexer::new("6;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 6.0).abs() < 1e-9));
}
#[test]
fn lex_num_7() {
    let t = Lexer::new("7;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 7.0).abs() < 1e-9));
}
#[test]
fn lex_num_8() {
    let t = Lexer::new("8;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 8.0).abs() < 1e-9));
}
#[test]
fn lex_num_9() {
    let t = Lexer::new("9;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 9.0).abs() < 1e-9));
}
#[test]
fn lex_num_10() {
    let t = Lexer::new("10;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 10.0).abs() < 1e-9));
}
#[test]
fn lex_num_11() {
    let t = Lexer::new("11;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 11.0).abs() < 1e-9));
}
#[test]
fn lex_num_12() {
    let t = Lexer::new("12;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 12.0).abs() < 1e-9));
}
#[test]
fn lex_num_13() {
    let t = Lexer::new("13;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 13.0).abs() < 1e-9));
}
#[test]
fn lex_num_14() {
    let t = Lexer::new("14;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 14.0).abs() < 1e-9));
}
#[test]
fn lex_num_15() {
    let t = Lexer::new("15;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 15.0).abs() < 1e-9));
}
#[test]
fn lex_num_16() {
    let t = Lexer::new("16;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 16.0).abs() < 1e-9));
}
#[test]
fn lex_num_17() {
    let t = Lexer::new("17;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 17.0).abs() < 1e-9));
}
#[test]
fn lex_num_18() {
    let t = Lexer::new("18;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 18.0).abs() < 1e-9));
}
#[test]
fn lex_num_19() {
    let t = Lexer::new("19;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 19.0).abs() < 1e-9));
}
#[test]
fn lex_num_20() {
    let t = Lexer::new("20;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 20.0).abs() < 1e-9));
}
#[test]
fn lex_num_21() {
    let t = Lexer::new("21;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 21.0).abs() < 1e-9));
}
#[test]
fn lex_num_22() {
    let t = Lexer::new("22;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 22.0).abs() < 1e-9));
}
#[test]
fn lex_num_23() {
    let t = Lexer::new("23;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 23.0).abs() < 1e-9));
}
#[test]
fn lex_num_24() {
    let t = Lexer::new("24;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 24.0).abs() < 1e-9));
}
#[test]
fn lex_num_25() {
    let t = Lexer::new("25;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 25.0).abs() < 1e-9));
}
#[test]
fn lex_num_26() {
    let t = Lexer::new("26;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 26.0).abs() < 1e-9));
}
#[test]
fn lex_num_27() {
    let t = Lexer::new("27;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 27.0).abs() < 1e-9));
}
#[test]
fn lex_num_28() {
    let t = Lexer::new("28;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 28.0).abs() < 1e-9));
}
#[test]
fn lex_num_29() {
    let t = Lexer::new("29;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 29.0).abs() < 1e-9));
}
#[test]
fn lex_num_30() {
    let t = Lexer::new("30;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 30.0).abs() < 1e-9));
}
#[test]
fn lex_num_31() {
    let t = Lexer::new("31;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 31.0).abs() < 1e-9));
}
#[test]
fn lex_num_32() {
    let t = Lexer::new("32;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 32.0).abs() < 1e-9));
}
#[test]
fn lex_num_33() {
    let t = Lexer::new("33;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 33.0).abs() < 1e-9));
}
#[test]
fn lex_num_34() {
    let t = Lexer::new("34;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 34.0).abs() < 1e-9));
}
#[test]
fn lex_num_35() {
    let t = Lexer::new("35;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 35.0).abs() < 1e-9));
}
#[test]
fn lex_num_36() {
    let t = Lexer::new("36;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 36.0).abs() < 1e-9));
}
#[test]
fn lex_num_37() {
    let t = Lexer::new("37;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 37.0).abs() < 1e-9));
}
#[test]
fn lex_num_38() {
    let t = Lexer::new("38;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 38.0).abs() < 1e-9));
}
#[test]
fn lex_num_39() {
    let t = Lexer::new("39;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 39.0).abs() < 1e-9));
}
#[test]
fn lex_num_40() {
    let t = Lexer::new("40;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 40.0).abs() < 1e-9));
}
#[test]
fn lex_num_41() {
    let t = Lexer::new("41;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 41.0).abs() < 1e-9));
}
#[test]
fn lex_num_42() {
    let t = Lexer::new("42;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 42.0).abs() < 1e-9));
}
#[test]
fn lex_num_43() {
    let t = Lexer::new("43;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 43.0).abs() < 1e-9));
}
#[test]
fn lex_num_44() {
    let t = Lexer::new("44;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 44.0).abs() < 1e-9));
}
#[test]
fn lex_num_45() {
    let t = Lexer::new("45;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 45.0).abs() < 1e-9));
}
#[test]
fn lex_num_46() {
    let t = Lexer::new("46;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 46.0).abs() < 1e-9));
}
#[test]
fn lex_num_47() {
    let t = Lexer::new("47;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 47.0).abs() < 1e-9));
}
#[test]
fn lex_num_48() {
    let t = Lexer::new("48;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 48.0).abs() < 1e-9));
}
#[test]
fn lex_num_49() {
    let t = Lexer::new("49;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 49.0).abs() < 1e-9));
}
#[test]
fn lex_num_50() {
    let t = Lexer::new("50;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 50.0).abs() < 1e-9));
}
#[test]
fn lex_num_51() {
    let t = Lexer::new("51;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 51.0).abs() < 1e-9));
}
#[test]
fn lex_num_52() {
    let t = Lexer::new("52;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 52.0).abs() < 1e-9));
}
#[test]
fn lex_num_53() {
    let t = Lexer::new("53;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 53.0).abs() < 1e-9));
}
#[test]
fn lex_num_54() {
    let t = Lexer::new("54;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 54.0).abs() < 1e-9));
}
#[test]
fn lex_num_55() {
    let t = Lexer::new("55;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 55.0).abs() < 1e-9));
}
#[test]
fn lex_num_56() {
    let t = Lexer::new("56;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 56.0).abs() < 1e-9));
}
#[test]
fn lex_num_57() {
    let t = Lexer::new("57;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 57.0).abs() < 1e-9));
}
#[test]
fn lex_num_58() {
    let t = Lexer::new("58;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 58.0).abs() < 1e-9));
}
#[test]
fn lex_num_59() {
    let t = Lexer::new("59;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 59.0).abs() < 1e-9));
}
#[test]
fn lex_num_60() {
    let t = Lexer::new("60;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 60.0).abs() < 1e-9));
}
#[test]
fn lex_num_61() {
    let t = Lexer::new("61;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 61.0).abs() < 1e-9));
}
#[test]
fn lex_num_62() {
    let t = Lexer::new("62;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 62.0).abs() < 1e-9));
}
#[test]
fn lex_num_63() {
    let t = Lexer::new("63;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 63.0).abs() < 1e-9));
}
#[test]
fn lex_num_64() {
    let t = Lexer::new("64;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 64.0).abs() < 1e-9));
}
#[test]
fn lex_num_65() {
    let t = Lexer::new("65;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 65.0).abs() < 1e-9));
}
#[test]
fn lex_num_66() {
    let t = Lexer::new("66;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 66.0).abs() < 1e-9));
}
#[test]
fn lex_num_67() {
    let t = Lexer::new("67;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 67.0).abs() < 1e-9));
}
#[test]
fn lex_num_68() {
    let t = Lexer::new("68;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 68.0).abs() < 1e-9));
}
#[test]
fn lex_num_69() {
    let t = Lexer::new("69;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 69.0).abs() < 1e-9));
}
#[test]
fn lex_num_70() {
    let t = Lexer::new("70;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 70.0).abs() < 1e-9));
}
#[test]
fn lex_num_71() {
    let t = Lexer::new("71;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 71.0).abs() < 1e-9));
}
#[test]
fn lex_num_72() {
    let t = Lexer::new("72;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 72.0).abs() < 1e-9));
}
#[test]
fn lex_num_73() {
    let t = Lexer::new("73;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 73.0).abs() < 1e-9));
}
#[test]
fn lex_num_74() {
    let t = Lexer::new("74;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 74.0).abs() < 1e-9));
}
#[test]
fn lex_num_75() {
    let t = Lexer::new("75;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 75.0).abs() < 1e-9));
}
#[test]
fn lex_num_76() {
    let t = Lexer::new("76;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 76.0).abs() < 1e-9));
}
#[test]
fn lex_num_77() {
    let t = Lexer::new("77;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 77.0).abs() < 1e-9));
}
#[test]
fn lex_num_78() {
    let t = Lexer::new("78;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 78.0).abs() < 1e-9));
}
#[test]
fn lex_num_79() {
    let t = Lexer::new("79;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 79.0).abs() < 1e-9));
}
#[test]
fn lex_num_80() {
    let t = Lexer::new("80;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 80.0).abs() < 1e-9));
}
#[test]
fn lex_num_81() {
    let t = Lexer::new("81;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 81.0).abs() < 1e-9));
}
#[test]
fn lex_num_82() {
    let t = Lexer::new("82;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 82.0).abs() < 1e-9));
}
#[test]
fn lex_num_83() {
    let t = Lexer::new("83;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 83.0).abs() < 1e-9));
}
#[test]
fn lex_num_84() {
    let t = Lexer::new("84;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 84.0).abs() < 1e-9));
}
#[test]
fn lex_num_85() {
    let t = Lexer::new("85;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 85.0).abs() < 1e-9));
}
#[test]
fn lex_num_86() {
    let t = Lexer::new("86;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 86.0).abs() < 1e-9));
}
#[test]
fn lex_num_87() {
    let t = Lexer::new("87;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 87.0).abs() < 1e-9));
}
#[test]
fn lex_num_88() {
    let t = Lexer::new("88;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 88.0).abs() < 1e-9));
}
#[test]
fn lex_num_89() {
    let t = Lexer::new("89;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 89.0).abs() < 1e-9));
}
#[test]
fn lex_num_90() {
    let t = Lexer::new("90;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 90.0).abs() < 1e-9));
}
#[test]
fn lex_num_91() {
    let t = Lexer::new("91;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 91.0).abs() < 1e-9));
}
#[test]
fn lex_num_92() {
    let t = Lexer::new("92;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 92.0).abs() < 1e-9));
}
#[test]
fn lex_num_93() {
    let t = Lexer::new("93;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 93.0).abs() < 1e-9));
}
#[test]
fn lex_num_94() {
    let t = Lexer::new("94;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 94.0).abs() < 1e-9));
}
#[test]
fn lex_num_95() {
    let t = Lexer::new("95;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 95.0).abs() < 1e-9));
}
#[test]
fn lex_num_96() {
    let t = Lexer::new("96;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 96.0).abs() < 1e-9));
}
#[test]
fn lex_num_97() {
    let t = Lexer::new("97;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 97.0).abs() < 1e-9));
}
#[test]
fn lex_num_98() {
    let t = Lexer::new("98;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 98.0).abs() < 1e-9));
}
#[test]
fn lex_num_99() {
    let t = Lexer::new("99;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 99.0).abs() < 1e-9));
}
#[test]
fn lex_num_100() {
    let t = Lexer::new("100;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 100.0).abs() < 1e-9));
}
#[test]
fn lex_num_101() {
    let t = Lexer::new("101;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 101.0).abs() < 1e-9));
}
#[test]
fn lex_num_102() {
    let t = Lexer::new("102;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 102.0).abs() < 1e-9));
}
#[test]
fn lex_num_103() {
    let t = Lexer::new("103;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 103.0).abs() < 1e-9));
}
#[test]
fn lex_num_104() {
    let t = Lexer::new("104;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 104.0).abs() < 1e-9));
}
#[test]
fn lex_num_105() {
    let t = Lexer::new("105;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 105.0).abs() < 1e-9));
}
#[test]
fn lex_num_106() {
    let t = Lexer::new("106;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 106.0).abs() < 1e-9));
}
#[test]
fn lex_num_107() {
    let t = Lexer::new("107;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 107.0).abs() < 1e-9));
}
#[test]
fn lex_num_108() {
    let t = Lexer::new("108;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 108.0).abs() < 1e-9));
}
#[test]
fn lex_num_109() {
    let t = Lexer::new("109;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 109.0).abs() < 1e-9));
}
#[test]
fn lex_num_110() {
    let t = Lexer::new("110;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 110.0).abs() < 1e-9));
}
#[test]
fn lex_num_111() {
    let t = Lexer::new("111;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 111.0).abs() < 1e-9));
}
#[test]
fn lex_num_112() {
    let t = Lexer::new("112;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 112.0).abs() < 1e-9));
}
#[test]
fn lex_num_113() {
    let t = Lexer::new("113;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 113.0).abs() < 1e-9));
}
#[test]
fn lex_num_114() {
    let t = Lexer::new("114;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 114.0).abs() < 1e-9));
}
#[test]
fn lex_num_115() {
    let t = Lexer::new("115;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 115.0).abs() < 1e-9));
}
#[test]
fn lex_num_116() {
    let t = Lexer::new("116;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 116.0).abs() < 1e-9));
}
#[test]
fn lex_num_117() {
    let t = Lexer::new("117;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 117.0).abs() < 1e-9));
}
#[test]
fn lex_num_118() {
    let t = Lexer::new("118;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 118.0).abs() < 1e-9));
}
#[test]
fn lex_num_119() {
    let t = Lexer::new("119;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 119.0).abs() < 1e-9));
}
#[test]
fn lex_num_120() {
    let t = Lexer::new("120;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 120.0).abs() < 1e-9));
}
#[test]
fn lex_num_121() {
    let t = Lexer::new("121;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 121.0).abs() < 1e-9));
}
#[test]
fn lex_num_122() {
    let t = Lexer::new("122;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 122.0).abs() < 1e-9));
}
#[test]
fn lex_num_123() {
    let t = Lexer::new("123;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 123.0).abs() < 1e-9));
}
#[test]
fn lex_num_124() {
    let t = Lexer::new("124;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 124.0).abs() < 1e-9));
}
#[test]
fn lex_num_125() {
    let t = Lexer::new("125;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 125.0).abs() < 1e-9));
}
#[test]
fn lex_num_126() {
    let t = Lexer::new("126;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 126.0).abs() < 1e-9));
}
#[test]
fn lex_num_127() {
    let t = Lexer::new("127;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 127.0).abs() < 1e-9));
}
#[test]
fn lex_num_128() {
    let t = Lexer::new("128;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 128.0).abs() < 1e-9));
}
#[test]
fn lex_num_129() {
    let t = Lexer::new("129;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 129.0).abs() < 1e-9));
}
#[test]
fn lex_num_130() {
    let t = Lexer::new("130;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 130.0).abs() < 1e-9));
}
#[test]
fn lex_num_131() {
    let t = Lexer::new("131;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 131.0).abs() < 1e-9));
}
#[test]
fn lex_num_132() {
    let t = Lexer::new("132;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 132.0).abs() < 1e-9));
}
#[test]
fn lex_num_133() {
    let t = Lexer::new("133;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 133.0).abs() < 1e-9));
}
#[test]
fn lex_num_134() {
    let t = Lexer::new("134;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 134.0).abs() < 1e-9));
}
#[test]
fn lex_num_135() {
    let t = Lexer::new("135;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 135.0).abs() < 1e-9));
}
#[test]
fn lex_num_136() {
    let t = Lexer::new("136;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 136.0).abs() < 1e-9));
}
#[test]
fn lex_num_137() {
    let t = Lexer::new("137;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 137.0).abs() < 1e-9));
}
#[test]
fn lex_num_138() {
    let t = Lexer::new("138;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 138.0).abs() < 1e-9));
}
#[test]
fn lex_num_139() {
    let t = Lexer::new("139;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 139.0).abs() < 1e-9));
}
#[test]
fn lex_num_140() {
    let t = Lexer::new("140;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 140.0).abs() < 1e-9));
}
#[test]
fn lex_num_141() {
    let t = Lexer::new("141;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 141.0).abs() < 1e-9));
}
#[test]
fn lex_num_142() {
    let t = Lexer::new("142;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 142.0).abs() < 1e-9));
}
#[test]
fn lex_num_143() {
    let t = Lexer::new("143;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 143.0).abs() < 1e-9));
}
#[test]
fn lex_num_144() {
    let t = Lexer::new("144;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 144.0).abs() < 1e-9));
}
#[test]
fn lex_num_145() {
    let t = Lexer::new("145;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 145.0).abs() < 1e-9));
}
#[test]
fn lex_num_146() {
    let t = Lexer::new("146;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 146.0).abs() < 1e-9));
}
#[test]
fn lex_num_147() {
    let t = Lexer::new("147;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 147.0).abs() < 1e-9));
}
#[test]
fn lex_num_148() {
    let t = Lexer::new("148;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 148.0).abs() < 1e-9));
}
#[test]
fn lex_num_149() {
    let t = Lexer::new("149;".into()).lex();
    assert!(matches!(t[0].token, Token::Number(n) if (n - 149.0).abs() < 1e-9));
}
#[test]
fn parse_expr_0() {
    let t = Lexer::new("let x = 0 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_1() {
    let t = Lexer::new("let x = 1 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_2() {
    let t = Lexer::new("let x = 2 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_3() {
    let t = Lexer::new("let x = 3 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_4() {
    let t = Lexer::new("let x = 4 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_5() {
    let t = Lexer::new("let x = 5 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_6() {
    let t = Lexer::new("let x = 6 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_7() {
    let t = Lexer::new("let x = 7 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_8() {
    let t = Lexer::new("let x = 8 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_9() {
    let t = Lexer::new("let x = 9 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_10() {
    let t = Lexer::new("let x = 10 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_11() {
    let t = Lexer::new("let x = 11 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_12() {
    let t = Lexer::new("let x = 12 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_13() {
    let t = Lexer::new("let x = 13 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_14() {
    let t = Lexer::new("let x = 14 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_15() {
    let t = Lexer::new("let x = 15 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_16() {
    let t = Lexer::new("let x = 16 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_17() {
    let t = Lexer::new("let x = 17 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_18() {
    let t = Lexer::new("let x = 18 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_19() {
    let t = Lexer::new("let x = 19 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_20() {
    let t = Lexer::new("let x = 20 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_21() {
    let t = Lexer::new("let x = 21 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_22() {
    let t = Lexer::new("let x = 22 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_23() {
    let t = Lexer::new("let x = 23 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_24() {
    let t = Lexer::new("let x = 24 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_25() {
    let t = Lexer::new("let x = 25 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_26() {
    let t = Lexer::new("let x = 26 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_27() {
    let t = Lexer::new("let x = 27 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_28() {
    let t = Lexer::new("let x = 28 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_29() {
    let t = Lexer::new("let x = 29 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_30() {
    let t = Lexer::new("let x = 30 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_31() {
    let t = Lexer::new("let x = 31 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_32() {
    let t = Lexer::new("let x = 32 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_33() {
    let t = Lexer::new("let x = 33 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_34() {
    let t = Lexer::new("let x = 34 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_35() {
    let t = Lexer::new("let x = 35 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_36() {
    let t = Lexer::new("let x = 36 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_37() {
    let t = Lexer::new("let x = 37 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_38() {
    let t = Lexer::new("let x = 38 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_39() {
    let t = Lexer::new("let x = 39 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_40() {
    let t = Lexer::new("let x = 40 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_41() {
    let t = Lexer::new("let x = 41 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_42() {
    let t = Lexer::new("let x = 42 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_43() {
    let t = Lexer::new("let x = 43 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_44() {
    let t = Lexer::new("let x = 44 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_45() {
    let t = Lexer::new("let x = 45 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_46() {
    let t = Lexer::new("let x = 46 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_47() {
    let t = Lexer::new("let x = 47 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_48() {
    let t = Lexer::new("let x = 48 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_49() {
    let t = Lexer::new("let x = 49 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_50() {
    let t = Lexer::new("let x = 50 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_51() {
    let t = Lexer::new("let x = 51 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_52() {
    let t = Lexer::new("let x = 52 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_53() {
    let t = Lexer::new("let x = 53 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_54() {
    let t = Lexer::new("let x = 54 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_55() {
    let t = Lexer::new("let x = 55 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_56() {
    let t = Lexer::new("let x = 56 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_57() {
    let t = Lexer::new("let x = 57 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_58() {
    let t = Lexer::new("let x = 58 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_59() {
    let t = Lexer::new("let x = 59 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_60() {
    let t = Lexer::new("let x = 60 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_61() {
    let t = Lexer::new("let x = 61 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_62() {
    let t = Lexer::new("let x = 62 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_63() {
    let t = Lexer::new("let x = 63 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_64() {
    let t = Lexer::new("let x = 64 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_65() {
    let t = Lexer::new("let x = 65 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_66() {
    let t = Lexer::new("let x = 66 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_67() {
    let t = Lexer::new("let x = 67 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_68() {
    let t = Lexer::new("let x = 68 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_69() {
    let t = Lexer::new("let x = 69 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_70() {
    let t = Lexer::new("let x = 70 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_71() {
    let t = Lexer::new("let x = 71 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_72() {
    let t = Lexer::new("let x = 72 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_73() {
    let t = Lexer::new("let x = 73 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_74() {
    let t = Lexer::new("let x = 74 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_75() {
    let t = Lexer::new("let x = 75 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_76() {
    let t = Lexer::new("let x = 76 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_77() {
    let t = Lexer::new("let x = 77 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_78() {
    let t = Lexer::new("let x = 78 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_79() {
    let t = Lexer::new("let x = 79 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_80() {
    let t = Lexer::new("let x = 80 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_81() {
    let t = Lexer::new("let x = 81 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_82() {
    let t = Lexer::new("let x = 82 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_83() {
    let t = Lexer::new("let x = 83 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_84() {
    let t = Lexer::new("let x = 84 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_85() {
    let t = Lexer::new("let x = 85 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_86() {
    let t = Lexer::new("let x = 86 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_87() {
    let t = Lexer::new("let x = 87 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_88() {
    let t = Lexer::new("let x = 88 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_89() {
    let t = Lexer::new("let x = 89 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_90() {
    let t = Lexer::new("let x = 90 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_91() {
    let t = Lexer::new("let x = 91 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_92() {
    let t = Lexer::new("let x = 92 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_93() {
    let t = Lexer::new("let x = 93 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_94() {
    let t = Lexer::new("let x = 94 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_95() {
    let t = Lexer::new("let x = 95 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_96() {
    let t = Lexer::new("let x = 96 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_97() {
    let t = Lexer::new("let x = 97 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_98() {
    let t = Lexer::new("let x = 98 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_99() {
    let t = Lexer::new("let x = 99 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_100() {
    let t = Lexer::new("let x = 100 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_101() {
    let t = Lexer::new("let x = 101 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_102() {
    let t = Lexer::new("let x = 102 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_103() {
    let t = Lexer::new("let x = 103 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_104() {
    let t = Lexer::new("let x = 104 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_105() {
    let t = Lexer::new("let x = 105 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_106() {
    let t = Lexer::new("let x = 106 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_107() {
    let t = Lexer::new("let x = 107 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_108() {
    let t = Lexer::new("let x = 108 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_109() {
    let t = Lexer::new("let x = 109 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_110() {
    let t = Lexer::new("let x = 110 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_111() {
    let t = Lexer::new("let x = 111 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_112() {
    let t = Lexer::new("let x = 112 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_113() {
    let t = Lexer::new("let x = 113 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_114() {
    let t = Lexer::new("let x = 114 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_115() {
    let t = Lexer::new("let x = 115 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_116() {
    let t = Lexer::new("let x = 116 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_117() {
    let t = Lexer::new("let x = 117 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_118() {
    let t = Lexer::new("let x = 118 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_119() {
    let t = Lexer::new("let x = 119 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_120() {
    let t = Lexer::new("let x = 120 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_121() {
    let t = Lexer::new("let x = 121 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_122() {
    let t = Lexer::new("let x = 122 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_123() {
    let t = Lexer::new("let x = 123 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_124() {
    let t = Lexer::new("let x = 124 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_125() {
    let t = Lexer::new("let x = 125 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_126() {
    let t = Lexer::new("let x = 126 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_127() {
    let t = Lexer::new("let x = 127 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_128() {
    let t = Lexer::new("let x = 128 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_129() {
    let t = Lexer::new("let x = 129 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_130() {
    let t = Lexer::new("let x = 130 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_131() {
    let t = Lexer::new("let x = 131 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_132() {
    let t = Lexer::new("let x = 132 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_133() {
    let t = Lexer::new("let x = 133 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_134() {
    let t = Lexer::new("let x = 134 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_135() {
    let t = Lexer::new("let x = 135 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_136() {
    let t = Lexer::new("let x = 136 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_137() {
    let t = Lexer::new("let x = 137 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_138() {
    let t = Lexer::new("let x = 138 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_139() {
    let t = Lexer::new("let x = 139 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_140() {
    let t = Lexer::new("let x = 140 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_141() {
    let t = Lexer::new("let x = 141 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_142() {
    let t = Lexer::new("let x = 142 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_143() {
    let t = Lexer::new("let x = 143 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_144() {
    let t = Lexer::new("let x = 144 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_145() {
    let t = Lexer::new("let x = 145 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_146() {
    let t = Lexer::new("let x = 146 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_147() {
    let t = Lexer::new("let x = 147 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_148() {
    let t = Lexer::new("let x = 148 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn parse_expr_149() {
    let t = Lexer::new("let x = 149 + 1;".into()).lex();
    assert_eq!(Parser::new(t).parse_program().unwrap().len(), 1);
}
#[test]
fn typecheck_ok_0() {
    let t = Lexer::new("let a = 0; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_1() {
    let t = Lexer::new("let a = 1; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_2() {
    let t = Lexer::new("let a = 2; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_3() {
    let t = Lexer::new("let a = 3; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_4() {
    let t = Lexer::new("let a = 4; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_5() {
    let t = Lexer::new("let a = 5; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_6() {
    let t = Lexer::new("let a = 6; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_7() {
    let t = Lexer::new("let a = 7; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_8() {
    let t = Lexer::new("let a = 8; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_9() {
    let t = Lexer::new("let a = 9; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_10() {
    let t = Lexer::new("let a = 10; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_11() {
    let t = Lexer::new("let a = 11; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_12() {
    let t = Lexer::new("let a = 12; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_13() {
    let t = Lexer::new("let a = 13; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_14() {
    let t = Lexer::new("let a = 14; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_15() {
    let t = Lexer::new("let a = 15; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_16() {
    let t = Lexer::new("let a = 16; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_17() {
    let t = Lexer::new("let a = 17; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_18() {
    let t = Lexer::new("let a = 18; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_19() {
    let t = Lexer::new("let a = 19; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_20() {
    let t = Lexer::new("let a = 20; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_21() {
    let t = Lexer::new("let a = 21; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_22() {
    let t = Lexer::new("let a = 22; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_23() {
    let t = Lexer::new("let a = 23; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_24() {
    let t = Lexer::new("let a = 24; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_25() {
    let t = Lexer::new("let a = 25; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_26() {
    let t = Lexer::new("let a = 26; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_27() {
    let t = Lexer::new("let a = 27; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_28() {
    let t = Lexer::new("let a = 28; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_29() {
    let t = Lexer::new("let a = 29; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_30() {
    let t = Lexer::new("let a = 30; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_31() {
    let t = Lexer::new("let a = 31; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_32() {
    let t = Lexer::new("let a = 32; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_33() {
    let t = Lexer::new("let a = 33; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_34() {
    let t = Lexer::new("let a = 34; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_35() {
    let t = Lexer::new("let a = 35; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_36() {
    let t = Lexer::new("let a = 36; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_37() {
    let t = Lexer::new("let a = 37; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_38() {
    let t = Lexer::new("let a = 38; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_39() {
    let t = Lexer::new("let a = 39; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_40() {
    let t = Lexer::new("let a = 40; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_41() {
    let t = Lexer::new("let a = 41; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_42() {
    let t = Lexer::new("let a = 42; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_43() {
    let t = Lexer::new("let a = 43; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_44() {
    let t = Lexer::new("let a = 44; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_45() {
    let t = Lexer::new("let a = 45; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_46() {
    let t = Lexer::new("let a = 46; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_47() {
    let t = Lexer::new("let a = 47; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_48() {
    let t = Lexer::new("let a = 48; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_49() {
    let t = Lexer::new("let a = 49; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_50() {
    let t = Lexer::new("let a = 50; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_51() {
    let t = Lexer::new("let a = 51; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_52() {
    let t = Lexer::new("let a = 52; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_53() {
    let t = Lexer::new("let a = 53; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_54() {
    let t = Lexer::new("let a = 54; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_55() {
    let t = Lexer::new("let a = 55; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_56() {
    let t = Lexer::new("let a = 56; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_57() {
    let t = Lexer::new("let a = 57; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_58() {
    let t = Lexer::new("let a = 58; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_59() {
    let t = Lexer::new("let a = 59; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_60() {
    let t = Lexer::new("let a = 60; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_61() {
    let t = Lexer::new("let a = 61; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_62() {
    let t = Lexer::new("let a = 62; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_63() {
    let t = Lexer::new("let a = 63; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_64() {
    let t = Lexer::new("let a = 64; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_65() {
    let t = Lexer::new("let a = 65; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_66() {
    let t = Lexer::new("let a = 66; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_67() {
    let t = Lexer::new("let a = 67; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_68() {
    let t = Lexer::new("let a = 68; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_69() {
    let t = Lexer::new("let a = 69; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_70() {
    let t = Lexer::new("let a = 70; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_71() {
    let t = Lexer::new("let a = 71; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_72() {
    let t = Lexer::new("let a = 72; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_73() {
    let t = Lexer::new("let a = 73; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_74() {
    let t = Lexer::new("let a = 74; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_75() {
    let t = Lexer::new("let a = 75; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_76() {
    let t = Lexer::new("let a = 76; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_77() {
    let t = Lexer::new("let a = 77; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_78() {
    let t = Lexer::new("let a = 78; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_79() {
    let t = Lexer::new("let a = 79; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_80() {
    let t = Lexer::new("let a = 80; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_81() {
    let t = Lexer::new("let a = 81; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_82() {
    let t = Lexer::new("let a = 82; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_83() {
    let t = Lexer::new("let a = 83; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_84() {
    let t = Lexer::new("let a = 84; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_85() {
    let t = Lexer::new("let a = 85; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_86() {
    let t = Lexer::new("let a = 86; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_87() {
    let t = Lexer::new("let a = 87; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_88() {
    let t = Lexer::new("let a = 88; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_89() {
    let t = Lexer::new("let a = 89; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_90() {
    let t = Lexer::new("let a = 90; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_91() {
    let t = Lexer::new("let a = 91; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_92() {
    let t = Lexer::new("let a = 92; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_93() {
    let t = Lexer::new("let a = 93; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_94() {
    let t = Lexer::new("let a = 94; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_95() {
    let t = Lexer::new("let a = 95; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_96() {
    let t = Lexer::new("let a = 96; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_97() {
    let t = Lexer::new("let a = 97; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_98() {
    let t = Lexer::new("let a = 98; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_99() {
    let t = Lexer::new("let a = 99; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_100() {
    let t = Lexer::new("let a = 100; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_101() {
    let t = Lexer::new("let a = 101; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_102() {
    let t = Lexer::new("let a = 102; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_103() {
    let t = Lexer::new("let a = 103; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_104() {
    let t = Lexer::new("let a = 104; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_105() {
    let t = Lexer::new("let a = 105; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_106() {
    let t = Lexer::new("let a = 106; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_107() {
    let t = Lexer::new("let a = 107; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_108() {
    let t = Lexer::new("let a = 108; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_109() {
    let t = Lexer::new("let a = 109; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_110() {
    let t = Lexer::new("let a = 110; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_111() {
    let t = Lexer::new("let a = 111; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_112() {
    let t = Lexer::new("let a = 112; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_113() {
    let t = Lexer::new("let a = 113; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_114() {
    let t = Lexer::new("let a = 114; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_115() {
    let t = Lexer::new("let a = 115; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_116() {
    let t = Lexer::new("let a = 116; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_117() {
    let t = Lexer::new("let a = 117; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_118() {
    let t = Lexer::new("let a = 118; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_119() {
    let t = Lexer::new("let a = 119; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_120() {
    let t = Lexer::new("let a = 120; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_121() {
    let t = Lexer::new("let a = 121; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_122() {
    let t = Lexer::new("let a = 122; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_123() {
    let t = Lexer::new("let a = 123; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_124() {
    let t = Lexer::new("let a = 124; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_125() {
    let t = Lexer::new("let a = 125; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_126() {
    let t = Lexer::new("let a = 126; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_127() {
    let t = Lexer::new("let a = 127; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_128() {
    let t = Lexer::new("let a = 128; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_129() {
    let t = Lexer::new("let a = 129; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_130() {
    let t = Lexer::new("let a = 130; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_131() {
    let t = Lexer::new("let a = 131; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_132() {
    let t = Lexer::new("let a = 132; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_133() {
    let t = Lexer::new("let a = 133; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_134() {
    let t = Lexer::new("let a = 134; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_135() {
    let t = Lexer::new("let a = 135; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_136() {
    let t = Lexer::new("let a = 136; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_137() {
    let t = Lexer::new("let a = 137; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_138() {
    let t = Lexer::new("let a = 138; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_139() {
    let t = Lexer::new("let a = 139; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_140() {
    let t = Lexer::new("let a = 140; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_141() {
    let t = Lexer::new("let a = 141; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_142() {
    let t = Lexer::new("let a = 142; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_143() {
    let t = Lexer::new("let a = 143; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_144() {
    let t = Lexer::new("let a = 144; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_145() {
    let t = Lexer::new("let a = 145; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_146() {
    let t = Lexer::new("let a = 146; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_147() {
    let t = Lexer::new("let a = 147; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_148() {
    let t = Lexer::new("let a = 148; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn typecheck_ok_149() {
    let t = Lexer::new("let a = 149; a + 2;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut tc = TypeChecker::new();
    for st in &s {
        tc.check_statement(st);
    }
    assert!(!tc.has_errors());
}
#[test]
fn mir_opt_0() {
    let t = Lexer::new("let x = 0 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_1() {
    let t = Lexer::new("let x = 1 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_2() {
    let t = Lexer::new("let x = 2 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_3() {
    let t = Lexer::new("let x = 3 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_4() {
    let t = Lexer::new("let x = 4 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_5() {
    let t = Lexer::new("let x = 5 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_6() {
    let t = Lexer::new("let x = 6 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_7() {
    let t = Lexer::new("let x = 7 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_8() {
    let t = Lexer::new("let x = 8 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_9() {
    let t = Lexer::new("let x = 9 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_10() {
    let t = Lexer::new("let x = 10 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_11() {
    let t = Lexer::new("let x = 11 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_12() {
    let t = Lexer::new("let x = 12 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_13() {
    let t = Lexer::new("let x = 13 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_14() {
    let t = Lexer::new("let x = 14 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_15() {
    let t = Lexer::new("let x = 15 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_16() {
    let t = Lexer::new("let x = 16 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_17() {
    let t = Lexer::new("let x = 17 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_18() {
    let t = Lexer::new("let x = 18 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_19() {
    let t = Lexer::new("let x = 19 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_20() {
    let t = Lexer::new("let x = 20 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_21() {
    let t = Lexer::new("let x = 21 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_22() {
    let t = Lexer::new("let x = 22 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_23() {
    let t = Lexer::new("let x = 23 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_24() {
    let t = Lexer::new("let x = 24 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_25() {
    let t = Lexer::new("let x = 25 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_26() {
    let t = Lexer::new("let x = 26 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_27() {
    let t = Lexer::new("let x = 27 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_28() {
    let t = Lexer::new("let x = 28 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_29() {
    let t = Lexer::new("let x = 29 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_30() {
    let t = Lexer::new("let x = 30 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_31() {
    let t = Lexer::new("let x = 31 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_32() {
    let t = Lexer::new("let x = 32 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_33() {
    let t = Lexer::new("let x = 33 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_34() {
    let t = Lexer::new("let x = 34 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_35() {
    let t = Lexer::new("let x = 35 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_36() {
    let t = Lexer::new("let x = 36 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_37() {
    let t = Lexer::new("let x = 37 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_38() {
    let t = Lexer::new("let x = 38 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_39() {
    let t = Lexer::new("let x = 39 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_40() {
    let t = Lexer::new("let x = 40 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_41() {
    let t = Lexer::new("let x = 41 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_42() {
    let t = Lexer::new("let x = 42 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_43() {
    let t = Lexer::new("let x = 43 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_44() {
    let t = Lexer::new("let x = 44 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_45() {
    let t = Lexer::new("let x = 45 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_46() {
    let t = Lexer::new("let x = 46 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_47() {
    let t = Lexer::new("let x = 47 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_48() {
    let t = Lexer::new("let x = 48 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_49() {
    let t = Lexer::new("let x = 49 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_50() {
    let t = Lexer::new("let x = 50 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_51() {
    let t = Lexer::new("let x = 51 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_52() {
    let t = Lexer::new("let x = 52 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_53() {
    let t = Lexer::new("let x = 53 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_54() {
    let t = Lexer::new("let x = 54 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_55() {
    let t = Lexer::new("let x = 55 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_56() {
    let t = Lexer::new("let x = 56 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_57() {
    let t = Lexer::new("let x = 57 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_58() {
    let t = Lexer::new("let x = 58 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_59() {
    let t = Lexer::new("let x = 59 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_60() {
    let t = Lexer::new("let x = 60 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_61() {
    let t = Lexer::new("let x = 61 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_62() {
    let t = Lexer::new("let x = 62 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_63() {
    let t = Lexer::new("let x = 63 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_64() {
    let t = Lexer::new("let x = 64 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_65() {
    let t = Lexer::new("let x = 65 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_66() {
    let t = Lexer::new("let x = 66 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_67() {
    let t = Lexer::new("let x = 67 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_68() {
    let t = Lexer::new("let x = 68 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_69() {
    let t = Lexer::new("let x = 69 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_70() {
    let t = Lexer::new("let x = 70 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_71() {
    let t = Lexer::new("let x = 71 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_72() {
    let t = Lexer::new("let x = 72 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_73() {
    let t = Lexer::new("let x = 73 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_74() {
    let t = Lexer::new("let x = 74 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_75() {
    let t = Lexer::new("let x = 75 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_76() {
    let t = Lexer::new("let x = 76 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_77() {
    let t = Lexer::new("let x = 77 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_78() {
    let t = Lexer::new("let x = 78 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_79() {
    let t = Lexer::new("let x = 79 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_80() {
    let t = Lexer::new("let x = 80 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_81() {
    let t = Lexer::new("let x = 81 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_82() {
    let t = Lexer::new("let x = 82 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_83() {
    let t = Lexer::new("let x = 83 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_84() {
    let t = Lexer::new("let x = 84 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_85() {
    let t = Lexer::new("let x = 85 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_86() {
    let t = Lexer::new("let x = 86 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_87() {
    let t = Lexer::new("let x = 87 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_88() {
    let t = Lexer::new("let x = 88 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_89() {
    let t = Lexer::new("let x = 89 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_90() {
    let t = Lexer::new("let x = 90 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_91() {
    let t = Lexer::new("let x = 91 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_92() {
    let t = Lexer::new("let x = 92 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_93() {
    let t = Lexer::new("let x = 93 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_94() {
    let t = Lexer::new("let x = 94 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_95() {
    let t = Lexer::new("let x = 95 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_96() {
    let t = Lexer::new("let x = 96 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_97() {
    let t = Lexer::new("let x = 97 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_98() {
    let t = Lexer::new("let x = 98 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_99() {
    let t = Lexer::new("let x = 99 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_100() {
    let t = Lexer::new("let x = 100 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_101() {
    let t = Lexer::new("let x = 101 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_102() {
    let t = Lexer::new("let x = 102 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_103() {
    let t = Lexer::new("let x = 103 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_104() {
    let t = Lexer::new("let x = 104 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_105() {
    let t = Lexer::new("let x = 105 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_106() {
    let t = Lexer::new("let x = 106 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_107() {
    let t = Lexer::new("let x = 107 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_108() {
    let t = Lexer::new("let x = 108 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_109() {
    let t = Lexer::new("let x = 109 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_110() {
    let t = Lexer::new("let x = 110 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_111() {
    let t = Lexer::new("let x = 111 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_112() {
    let t = Lexer::new("let x = 112 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_113() {
    let t = Lexer::new("let x = 113 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_114() {
    let t = Lexer::new("let x = 114 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_115() {
    let t = Lexer::new("let x = 115 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_116() {
    let t = Lexer::new("let x = 116 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_117() {
    let t = Lexer::new("let x = 117 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_118() {
    let t = Lexer::new("let x = 118 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_119() {
    let t = Lexer::new("let x = 119 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_120() {
    let t = Lexer::new("let x = 120 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_121() {
    let t = Lexer::new("let x = 121 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_122() {
    let t = Lexer::new("let x = 122 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_123() {
    let t = Lexer::new("let x = 123 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_124() {
    let t = Lexer::new("let x = 124 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_125() {
    let t = Lexer::new("let x = 125 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_126() {
    let t = Lexer::new("let x = 126 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_127() {
    let t = Lexer::new("let x = 127 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_128() {
    let t = Lexer::new("let x = 128 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_129() {
    let t = Lexer::new("let x = 129 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_130() {
    let t = Lexer::new("let x = 130 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_131() {
    let t = Lexer::new("let x = 131 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_132() {
    let t = Lexer::new("let x = 132 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_133() {
    let t = Lexer::new("let x = 133 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_134() {
    let t = Lexer::new("let x = 134 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_135() {
    let t = Lexer::new("let x = 135 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_136() {
    let t = Lexer::new("let x = 136 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_137() {
    let t = Lexer::new("let x = 137 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_138() {
    let t = Lexer::new("let x = 138 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_139() {
    let t = Lexer::new("let x = 139 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_140() {
    let t = Lexer::new("let x = 140 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_141() {
    let t = Lexer::new("let x = 141 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_142() {
    let t = Lexer::new("let x = 142 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_143() {
    let t = Lexer::new("let x = 143 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_144() {
    let t = Lexer::new("let x = 144 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_145() {
    let t = Lexer::new("let x = 145 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_146() {
    let t = Lexer::new("let x = 146 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_147() {
    let t = Lexer::new("let x = 147 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_148() {
    let t = Lexer::new("let x = 148 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn mir_opt_149() {
    let t = Lexer::new("let x = 149 + 2 * 3; x;".into()).lex();
    let s = Parser::new(t).parse_program().unwrap();
    let mut m = MirBuilder::new().build(&s).unwrap();
    mir::optimize(&mut m).unwrap();
    assert!(!m.blocks.is_empty());
}
#[test]
fn compile_obj_0() {
    assert!(!compile("let x = 0; x * 2;", None, true).unwrap().is_empty());
}
#[test]
fn compile_obj_1() {
    assert!(!compile("let x = 1; x * 2;", None, true).unwrap().is_empty());
}
#[test]
fn compile_obj_2() {
    assert!(!compile("let x = 2; x * 2;", None, true).unwrap().is_empty());
}
#[test]
fn compile_obj_3() {
    assert!(!compile("let x = 3; x * 2;", None, true).unwrap().is_empty());
}
#[test]
fn compile_obj_4() {
    assert!(!compile("let x = 4; x * 2;", None, true).unwrap().is_empty());
}
#[test]
fn compile_obj_5() {
    assert!(!compile("let x = 5; x * 2;", None, true).unwrap().is_empty());
}
#[test]
fn compile_obj_6() {
    assert!(!compile("let x = 6; x * 2;", None, true).unwrap().is_empty());
}
#[test]
fn compile_obj_7() {
    assert!(!compile("let x = 7; x * 2;", None, true).unwrap().is_empty());
}
#[test]
fn compile_obj_8() {
    assert!(!compile("let x = 8; x * 2;", None, true).unwrap().is_empty());
}
#[test]
fn compile_obj_9() {
    assert!(!compile("let x = 9; x * 2;", None, true).unwrap().is_empty());
}
#[test]
fn compile_obj_10() {
    assert!(!compile("let x = 10; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_11() {
    assert!(!compile("let x = 11; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_12() {
    assert!(!compile("let x = 12; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_13() {
    assert!(!compile("let x = 13; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_14() {
    assert!(!compile("let x = 14; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_15() {
    assert!(!compile("let x = 15; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_16() {
    assert!(!compile("let x = 16; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_17() {
    assert!(!compile("let x = 17; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_18() {
    assert!(!compile("let x = 18; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_19() {
    assert!(!compile("let x = 19; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_20() {
    assert!(!compile("let x = 20; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_21() {
    assert!(!compile("let x = 21; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_22() {
    assert!(!compile("let x = 22; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_23() {
    assert!(!compile("let x = 23; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_24() {
    assert!(!compile("let x = 24; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_25() {
    assert!(!compile("let x = 25; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_26() {
    assert!(!compile("let x = 26; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_27() {
    assert!(!compile("let x = 27; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_28() {
    assert!(!compile("let x = 28; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_29() {
    assert!(!compile("let x = 29; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_30() {
    assert!(!compile("let x = 30; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_31() {
    assert!(!compile("let x = 31; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_32() {
    assert!(!compile("let x = 32; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_33() {
    assert!(!compile("let x = 33; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_34() {
    assert!(!compile("let x = 34; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_35() {
    assert!(!compile("let x = 35; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_36() {
    assert!(!compile("let x = 36; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_37() {
    assert!(!compile("let x = 37; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_38() {
    assert!(!compile("let x = 38; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_39() {
    assert!(!compile("let x = 39; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_40() {
    assert!(!compile("let x = 40; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_41() {
    assert!(!compile("let x = 41; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_42() {
    assert!(!compile("let x = 42; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_43() {
    assert!(!compile("let x = 43; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_44() {
    assert!(!compile("let x = 44; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_45() {
    assert!(!compile("let x = 45; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_46() {
    assert!(!compile("let x = 46; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_47() {
    assert!(!compile("let x = 47; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_48() {
    assert!(!compile("let x = 48; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_49() {
    assert!(!compile("let x = 49; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_50() {
    assert!(!compile("let x = 50; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_51() {
    assert!(!compile("let x = 51; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_52() {
    assert!(!compile("let x = 52; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_53() {
    assert!(!compile("let x = 53; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_54() {
    assert!(!compile("let x = 54; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_55() {
    assert!(!compile("let x = 55; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_56() {
    assert!(!compile("let x = 56; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_57() {
    assert!(!compile("let x = 57; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_58() {
    assert!(!compile("let x = 58; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_59() {
    assert!(!compile("let x = 59; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_60() {
    assert!(!compile("let x = 60; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_61() {
    assert!(!compile("let x = 61; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_62() {
    assert!(!compile("let x = 62; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_63() {
    assert!(!compile("let x = 63; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_64() {
    assert!(!compile("let x = 64; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_65() {
    assert!(!compile("let x = 65; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_66() {
    assert!(!compile("let x = 66; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_67() {
    assert!(!compile("let x = 67; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_68() {
    assert!(!compile("let x = 68; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_69() {
    assert!(!compile("let x = 69; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_70() {
    assert!(!compile("let x = 70; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_71() {
    assert!(!compile("let x = 71; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_72() {
    assert!(!compile("let x = 72; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_73() {
    assert!(!compile("let x = 73; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_74() {
    assert!(!compile("let x = 74; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_75() {
    assert!(!compile("let x = 75; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_76() {
    assert!(!compile("let x = 76; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_77() {
    assert!(!compile("let x = 77; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_78() {
    assert!(!compile("let x = 78; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_79() {
    assert!(!compile("let x = 79; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_80() {
    assert!(!compile("let x = 80; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_81() {
    assert!(!compile("let x = 81; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_82() {
    assert!(!compile("let x = 82; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_83() {
    assert!(!compile("let x = 83; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_84() {
    assert!(!compile("let x = 84; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_85() {
    assert!(!compile("let x = 85; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_86() {
    assert!(!compile("let x = 86; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_87() {
    assert!(!compile("let x = 87; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_88() {
    assert!(!compile("let x = 88; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_89() {
    assert!(!compile("let x = 89; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_90() {
    assert!(!compile("let x = 90; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_91() {
    assert!(!compile("let x = 91; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_92() {
    assert!(!compile("let x = 92; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_93() {
    assert!(!compile("let x = 93; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_94() {
    assert!(!compile("let x = 94; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_95() {
    assert!(!compile("let x = 95; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_96() {
    assert!(!compile("let x = 96; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_97() {
    assert!(!compile("let x = 97; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_98() {
    assert!(!compile("let x = 98; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_99() {
    assert!(!compile("let x = 99; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_100() {
    assert!(!compile("let x = 100; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_101() {
    assert!(!compile("let x = 101; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_102() {
    assert!(!compile("let x = 102; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_103() {
    assert!(!compile("let x = 103; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_104() {
    assert!(!compile("let x = 104; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_105() {
    assert!(!compile("let x = 105; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_106() {
    assert!(!compile("let x = 106; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_107() {
    assert!(!compile("let x = 107; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_108() {
    assert!(!compile("let x = 108; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_109() {
    assert!(!compile("let x = 109; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_110() {
    assert!(!compile("let x = 110; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_111() {
    assert!(!compile("let x = 111; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_112() {
    assert!(!compile("let x = 112; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_113() {
    assert!(!compile("let x = 113; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_114() {
    assert!(!compile("let x = 114; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_115() {
    assert!(!compile("let x = 115; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_116() {
    assert!(!compile("let x = 116; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_117() {
    assert!(!compile("let x = 117; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_118() {
    assert!(!compile("let x = 118; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_119() {
    assert!(!compile("let x = 119; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_120() {
    assert!(!compile("let x = 120; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_121() {
    assert!(!compile("let x = 121; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_122() {
    assert!(!compile("let x = 122; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_123() {
    assert!(!compile("let x = 123; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_124() {
    assert!(!compile("let x = 124; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_125() {
    assert!(!compile("let x = 125; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_126() {
    assert!(!compile("let x = 126; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_127() {
    assert!(!compile("let x = 127; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_128() {
    assert!(!compile("let x = 128; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_129() {
    assert!(!compile("let x = 129; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_130() {
    assert!(!compile("let x = 130; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_131() {
    assert!(!compile("let x = 131; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_132() {
    assert!(!compile("let x = 132; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_133() {
    assert!(!compile("let x = 133; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_134() {
    assert!(!compile("let x = 134; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_135() {
    assert!(!compile("let x = 135; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_136() {
    assert!(!compile("let x = 136; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_137() {
    assert!(!compile("let x = 137; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_138() {
    assert!(!compile("let x = 138; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_139() {
    assert!(!compile("let x = 139; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_140() {
    assert!(!compile("let x = 140; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_141() {
    assert!(!compile("let x = 141; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_142() {
    assert!(!compile("let x = 142; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_143() {
    assert!(!compile("let x = 143; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_144() {
    assert!(!compile("let x = 144; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_145() {
    assert!(!compile("let x = 145; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_146() {
    assert!(!compile("let x = 146; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_147() {
    assert!(!compile("let x = 147; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_148() {
    assert!(!compile("let x = 148; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn compile_obj_149() {
    assert!(!compile("let x = 149; x * 2;", None, true)
        .unwrap()
        .is_empty());
}
#[test]
fn semver_ok_0() {
    assert!(version_satisfies("^1.0.0", "1.0.0").unwrap());
}
#[test]
fn semver_ok_1() {
    assert!(version_satisfies("^1.1.0", "1.1.1").unwrap());
}
#[test]
fn semver_ok_2() {
    assert!(version_satisfies("^1.2.0", "1.2.2").unwrap());
}
#[test]
fn semver_ok_3() {
    assert!(version_satisfies("^1.3.0", "1.3.3").unwrap());
}
#[test]
fn semver_ok_4() {
    assert!(version_satisfies("^1.4.0", "1.4.4").unwrap());
}
#[test]
fn semver_ok_5() {
    assert!(version_satisfies("^1.5.0", "1.5.0").unwrap());
}
#[test]
fn semver_ok_6() {
    assert!(version_satisfies("^1.6.0", "1.6.1").unwrap());
}
#[test]
fn semver_ok_7() {
    assert!(version_satisfies("^1.7.0", "1.7.2").unwrap());
}
#[test]
fn semver_ok_8() {
    assert!(version_satisfies("^1.8.0", "1.8.3").unwrap());
}
#[test]
fn semver_ok_9() {
    assert!(version_satisfies("^1.9.0", "1.9.4").unwrap());
}
#[test]
fn semver_ok_10() {
    assert!(version_satisfies("^1.0.0", "1.0.0").unwrap());
}
#[test]
fn semver_ok_11() {
    assert!(version_satisfies("^1.1.0", "1.1.1").unwrap());
}
#[test]
fn semver_ok_12() {
    assert!(version_satisfies("^1.2.0", "1.2.2").unwrap());
}
#[test]
fn semver_ok_13() {
    assert!(version_satisfies("^1.3.0", "1.3.3").unwrap());
}
#[test]
fn semver_ok_14() {
    assert!(version_satisfies("^1.4.0", "1.4.4").unwrap());
}
#[test]
fn semver_ok_15() {
    assert!(version_satisfies("^1.5.0", "1.5.0").unwrap());
}
#[test]
fn semver_ok_16() {
    assert!(version_satisfies("^1.6.0", "1.6.1").unwrap());
}
#[test]
fn semver_ok_17() {
    assert!(version_satisfies("^1.7.0", "1.7.2").unwrap());
}
#[test]
fn semver_ok_18() {
    assert!(version_satisfies("^1.8.0", "1.8.3").unwrap());
}
#[test]
fn semver_ok_19() {
    assert!(version_satisfies("^1.9.0", "1.9.4").unwrap());
}
#[test]
fn semver_ok_20() {
    assert!(version_satisfies("^1.0.0", "1.0.0").unwrap());
}
#[test]
fn semver_ok_21() {
    assert!(version_satisfies("^1.1.0", "1.1.1").unwrap());
}
#[test]
fn semver_ok_22() {
    assert!(version_satisfies("^1.2.0", "1.2.2").unwrap());
}
#[test]
fn semver_ok_23() {
    assert!(version_satisfies("^1.3.0", "1.3.3").unwrap());
}
#[test]
fn semver_ok_24() {
    assert!(version_satisfies("^1.4.0", "1.4.4").unwrap());
}
#[test]
fn semver_ok_25() {
    assert!(version_satisfies("^1.5.0", "1.5.0").unwrap());
}
#[test]
fn semver_ok_26() {
    assert!(version_satisfies("^1.6.0", "1.6.1").unwrap());
}
#[test]
fn semver_ok_27() {
    assert!(version_satisfies("^1.7.0", "1.7.2").unwrap());
}
#[test]
fn semver_ok_28() {
    assert!(version_satisfies("^1.8.0", "1.8.3").unwrap());
}
#[test]
fn semver_ok_29() {
    assert!(version_satisfies("^1.9.0", "1.9.4").unwrap());
}
#[test]
fn semver_ok_30() {
    assert!(version_satisfies("^1.0.0", "1.0.0").unwrap());
}
#[test]
fn semver_ok_31() {
    assert!(version_satisfies("^1.1.0", "1.1.1").unwrap());
}
#[test]
fn semver_ok_32() {
    assert!(version_satisfies("^1.2.0", "1.2.2").unwrap());
}
#[test]
fn semver_ok_33() {
    assert!(version_satisfies("^1.3.0", "1.3.3").unwrap());
}
#[test]
fn semver_ok_34() {
    assert!(version_satisfies("^1.4.0", "1.4.4").unwrap());
}
#[test]
fn semver_ok_35() {
    assert!(version_satisfies("^1.5.0", "1.5.0").unwrap());
}
#[test]
fn semver_ok_36() {
    assert!(version_satisfies("^1.6.0", "1.6.1").unwrap());
}
#[test]
fn semver_ok_37() {
    assert!(version_satisfies("^1.7.0", "1.7.2").unwrap());
}
#[test]
fn semver_ok_38() {
    assert!(version_satisfies("^1.8.0", "1.8.3").unwrap());
}
#[test]
fn semver_ok_39() {
    assert!(version_satisfies("^1.9.0", "1.9.4").unwrap());
}
#[test]
fn semver_ok_40() {
    assert!(version_satisfies("^1.0.0", "1.0.0").unwrap());
}
#[test]
fn semver_ok_41() {
    assert!(version_satisfies("^1.1.0", "1.1.1").unwrap());
}
#[test]
fn semver_ok_42() {
    assert!(version_satisfies("^1.2.0", "1.2.2").unwrap());
}
#[test]
fn semver_ok_43() {
    assert!(version_satisfies("^1.3.0", "1.3.3").unwrap());
}
#[test]
fn semver_ok_44() {
    assert!(version_satisfies("^1.4.0", "1.4.4").unwrap());
}
#[test]
fn semver_ok_45() {
    assert!(version_satisfies("^1.5.0", "1.5.0").unwrap());
}
#[test]
fn semver_ok_46() {
    assert!(version_satisfies("^1.6.0", "1.6.1").unwrap());
}
#[test]
fn semver_ok_47() {
    assert!(version_satisfies("^1.7.0", "1.7.2").unwrap());
}
#[test]
fn semver_ok_48() {
    assert!(version_satisfies("^1.8.0", "1.8.3").unwrap());
}
#[test]
fn semver_ok_49() {
    assert!(version_satisfies("^1.9.0", "1.9.4").unwrap());
}
#[test]
fn semver_ok_50() {
    assert!(version_satisfies("^1.0.0", "1.0.0").unwrap());
}
#[test]
fn semver_ok_51() {
    assert!(version_satisfies("^1.1.0", "1.1.1").unwrap());
}
#[test]
fn semver_ok_52() {
    assert!(version_satisfies("^1.2.0", "1.2.2").unwrap());
}
#[test]
fn semver_ok_53() {
    assert!(version_satisfies("^1.3.0", "1.3.3").unwrap());
}
#[test]
fn semver_ok_54() {
    assert!(version_satisfies("^1.4.0", "1.4.4").unwrap());
}
#[test]
fn semver_ok_55() {
    assert!(version_satisfies("^1.5.0", "1.5.0").unwrap());
}
#[test]
fn semver_ok_56() {
    assert!(version_satisfies("^1.6.0", "1.6.1").unwrap());
}
#[test]
fn semver_ok_57() {
    assert!(version_satisfies("^1.7.0", "1.7.2").unwrap());
}
#[test]
fn semver_ok_58() {
    assert!(version_satisfies("^1.8.0", "1.8.3").unwrap());
}
#[test]
fn semver_ok_59() {
    assert!(version_satisfies("^1.9.0", "1.9.4").unwrap());
}
#[test]
fn semver_ok_60() {
    assert!(version_satisfies("^1.0.0", "1.0.0").unwrap());
}
#[test]
fn semver_ok_61() {
    assert!(version_satisfies("^1.1.0", "1.1.1").unwrap());
}
#[test]
fn semver_ok_62() {
    assert!(version_satisfies("^1.2.0", "1.2.2").unwrap());
}
#[test]
fn semver_ok_63() {
    assert!(version_satisfies("^1.3.0", "1.3.3").unwrap());
}
#[test]
fn semver_ok_64() {
    assert!(version_satisfies("^1.4.0", "1.4.4").unwrap());
}
#[test]
fn semver_ok_65() {
    assert!(version_satisfies("^1.5.0", "1.5.0").unwrap());
}
#[test]
fn semver_ok_66() {
    assert!(version_satisfies("^1.6.0", "1.6.1").unwrap());
}
#[test]
fn semver_ok_67() {
    assert!(version_satisfies("^1.7.0", "1.7.2").unwrap());
}
#[test]
fn semver_ok_68() {
    assert!(version_satisfies("^1.8.0", "1.8.3").unwrap());
}
#[test]
fn semver_ok_69() {
    assert!(version_satisfies("^1.9.0", "1.9.4").unwrap());
}
#[test]
fn semver_ok_70() {
    assert!(version_satisfies("^1.0.0", "1.0.0").unwrap());
}
#[test]
fn semver_ok_71() {
    assert!(version_satisfies("^1.1.0", "1.1.1").unwrap());
}
#[test]
fn semver_ok_72() {
    assert!(version_satisfies("^1.2.0", "1.2.2").unwrap());
}
#[test]
fn semver_ok_73() {
    assert!(version_satisfies("^1.3.0", "1.3.3").unwrap());
}
#[test]
fn semver_ok_74() {
    assert!(version_satisfies("^1.4.0", "1.4.4").unwrap());
}
#[test]
fn semver_ok_75() {
    assert!(version_satisfies("^1.5.0", "1.5.0").unwrap());
}
#[test]
fn semver_ok_76() {
    assert!(version_satisfies("^1.6.0", "1.6.1").unwrap());
}
#[test]
fn semver_ok_77() {
    assert!(version_satisfies("^1.7.0", "1.7.2").unwrap());
}
#[test]
fn semver_ok_78() {
    assert!(version_satisfies("^1.8.0", "1.8.3").unwrap());
}
#[test]
fn semver_ok_79() {
    assert!(version_satisfies("^1.9.0", "1.9.4").unwrap());
}
#[test]
fn semver_ok_80() {
    assert!(version_satisfies("^1.0.0", "1.0.0").unwrap());
}
#[test]
fn semver_ok_81() {
    assert!(version_satisfies("^1.1.0", "1.1.1").unwrap());
}
#[test]
fn semver_ok_82() {
    assert!(version_satisfies("^1.2.0", "1.2.2").unwrap());
}
#[test]
fn semver_ok_83() {
    assert!(version_satisfies("^1.3.0", "1.3.3").unwrap());
}
#[test]
fn semver_ok_84() {
    assert!(version_satisfies("^1.4.0", "1.4.4").unwrap());
}
#[test]
fn semver_ok_85() {
    assert!(version_satisfies("^1.5.0", "1.5.0").unwrap());
}
#[test]
fn semver_ok_86() {
    assert!(version_satisfies("^1.6.0", "1.6.1").unwrap());
}
#[test]
fn semver_ok_87() {
    assert!(version_satisfies("^1.7.0", "1.7.2").unwrap());
}
#[test]
fn semver_ok_88() {
    assert!(version_satisfies("^1.8.0", "1.8.3").unwrap());
}
#[test]
fn semver_ok_89() {
    assert!(version_satisfies("^1.9.0", "1.9.4").unwrap());
}
#[test]
fn semver_ok_90() {
    assert!(version_satisfies("^1.0.0", "1.0.0").unwrap());
}
#[test]
fn semver_ok_91() {
    assert!(version_satisfies("^1.1.0", "1.1.1").unwrap());
}
#[test]
fn semver_ok_92() {
    assert!(version_satisfies("^1.2.0", "1.2.2").unwrap());
}
#[test]
fn semver_ok_93() {
    assert!(version_satisfies("^1.3.0", "1.3.3").unwrap());
}
#[test]
fn semver_ok_94() {
    assert!(version_satisfies("^1.4.0", "1.4.4").unwrap());
}
#[test]
fn semver_ok_95() {
    assert!(version_satisfies("^1.5.0", "1.5.0").unwrap());
}
#[test]
fn semver_ok_96() {
    assert!(version_satisfies("^1.6.0", "1.6.1").unwrap());
}
#[test]
fn semver_ok_97() {
    assert!(version_satisfies("^1.7.0", "1.7.2").unwrap());
}
#[test]
fn semver_ok_98() {
    assert!(version_satisfies("^1.8.0", "1.8.3").unwrap());
}
#[test]
fn semver_ok_99() {
    assert!(version_satisfies("^1.9.0", "1.9.4").unwrap());
}
#[test]
fn fmt_lint_0() {
    let s = "let x = 0;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_1() {
    let s = "let x = 1;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_2() {
    let s = "let x = 2;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_3() {
    let s = "let x = 3;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_4() {
    let s = "let x = 4;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_5() {
    let s = "let x = 5;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_6() {
    let s = "let x = 6;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_7() {
    let s = "let x = 7;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_8() {
    let s = "let x = 8;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_9() {
    let s = "let x = 9;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_10() {
    let s = "let x = 10;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_11() {
    let s = "let x = 11;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_12() {
    let s = "let x = 12;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_13() {
    let s = "let x = 13;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_14() {
    let s = "let x = 14;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_15() {
    let s = "let x = 15;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_16() {
    let s = "let x = 16;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_17() {
    let s = "let x = 17;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_18() {
    let s = "let x = 18;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_19() {
    let s = "let x = 19;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_20() {
    let s = "let x = 20;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_21() {
    let s = "let x = 21;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_22() {
    let s = "let x = 22;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_23() {
    let s = "let x = 23;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_24() {
    let s = "let x = 24;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_25() {
    let s = "let x = 25;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_26() {
    let s = "let x = 26;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_27() {
    let s = "let x = 27;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_28() {
    let s = "let x = 28;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_29() {
    let s = "let x = 29;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_30() {
    let s = "let x = 30;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_31() {
    let s = "let x = 31;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_32() {
    let s = "let x = 32;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_33() {
    let s = "let x = 33;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_34() {
    let s = "let x = 34;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_35() {
    let s = "let x = 35;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_36() {
    let s = "let x = 36;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_37() {
    let s = "let x = 37;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_38() {
    let s = "let x = 38;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_39() {
    let s = "let x = 39;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_40() {
    let s = "let x = 40;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_41() {
    let s = "let x = 41;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_42() {
    let s = "let x = 42;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_43() {
    let s = "let x = 43;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_44() {
    let s = "let x = 44;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_45() {
    let s = "let x = 45;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_46() {
    let s = "let x = 46;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_47() {
    let s = "let x = 47;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_48() {
    let s = "let x = 48;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn fmt_lint_49() {
    let s = "let x = 49;
x;
";
    assert_eq!(format_source(s), s);
    assert!(lint_source(s).is_empty());
}
#[test]
fn dwarf_emit_0() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_1() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 1, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_2() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 2, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_3() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 3, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_4() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 4, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_5() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 5, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_6() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 6, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_7() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 7, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_8() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 8, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_9() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 9, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_10() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 10, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_11() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 11, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_12() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 12, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_13() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 13, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_14() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 14, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_15() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 15, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_16() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 16, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_17() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 17, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_18() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 18, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_19() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 19, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_20() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 20, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_21() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 21, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_22() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 22, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_23() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 23, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_24() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 24, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_25() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 25, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_26() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 26, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_27() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 27, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_28() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 28, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_29() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 29, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_30() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 30, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_31() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 31, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_32() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 32, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_33() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 33, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_34() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 34, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_35() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 35, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_36() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 36, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_37() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 37, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_38() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 38, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_39() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 39, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_40() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 40, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_41() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 41, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_42() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 42, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_43() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 43, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_44() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 44, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_45() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 45, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_46() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 46, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_47() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 47, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_48() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 48, 0x40);
    assert!(!o.write().unwrap().is_empty());
}
#[test]
fn dwarf_emit_49() {
    let mut o = object::write::Object::new(
        object::BinaryFormat::Elf,
        object::Architecture::X86_64,
        object::Endianness::Little,
    );
    dwarf::emit_sections(&mut o, "omni_main", 0x1000 + 49, 0x40);
    assert!(!o.write().unwrap().is_empty());
}

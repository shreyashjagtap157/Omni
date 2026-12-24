$ErrorActionPreference = "Stop"
$compiler = "target\debug\omni-compile.exe"
$tmpDir = Join-Path $env:TEMP "omni_manual_50"
New-Item -ItemType Directory -Force -Path $tmpDir | Out-Null

$cases = @(
    @{ name="01_hello"; src='print("Hello, Omni!");'; expected="Hello, Omni!" },
    @{ name="02_int_lit"; src='print(42);'; expected="42.0" },
    @{ name="03_float_lit"; src='print(3.5);'; expected="3.5" },
    @{ name="04_neg_lit"; src='print(-7);'; expected="-7.0" },
    @{ name="05_bool_true"; src='print(true);'; expected="true" },
    @{ name="06_bool_false"; src='print(false);'; expected="false" },
    @{ name="07_nil_lit"; src='print(nil);'; expected="nil" },
    @{ name="08_short_str"; src='print("hi");'; expected="hi" },
    @{ name="09_long_str"; src='print("hello world!");'; expected="hello world!" },
    @{ name="10_add"; src='print(10 + 5);'; expected="15.0" },
    @{ name="11_sub"; src='print(10 - 3);'; expected="7.0" },
    @{ name="12_mul"; src='print(6 * 7);'; expected="42.0" },
    @{ name="13_div"; src='print(20 / 4);'; expected="5.0" },
    @{ name="14_mod"; src='print(17 % 5);'; expected="2.0" },
    @{ name="15_prec"; src='print(2 + 3 * 4);'; expected="14.0" },
    @{ name="16_parens"; src='print((2 + 3) * 4);'; expected="20.0" },
    @{ name="17_eq_true"; src='print(5 == 5);'; expected="true" },
    @{ name="18_eq_false"; src='print(5 == 6);'; expected="false" },
    @{ name="19_ne"; src='print(5 != 6);'; expected="true" },
    @{ name="20_lt"; src='print(3 < 5);'; expected="true" },
    @{ name="21_le"; src='print(5 <= 5);'; expected="true" },
    @{ name="22_gt"; src='print(9 > 2);'; expected="true" },
    @{ name="23_ge"; src='print(4 >= 4);'; expected="true" },
    @{ name="24_not_true"; src='print(!true);'; expected="false" },
    @{ name="25_not_false"; src='print(!false);'; expected="true" },
    @{ name="26_let_var"; src='let x = 99; print(x);'; expected="99.0" },
    @{ name="27_let_expr"; src='let a = 4; let b = a * 2 + 1; print(b);'; expected="9.0" },
    @{ name="28_if_true"; src='if 10 > 5 { print(1); } else { print(0); }'; expected="1.0" },
    @{ name="29_if_false"; src='if 2 > 5 { print(1); } else { print(0); }'; expected="0.0" },
    @{ name="30_fn_0arg"; src='fn five() { return 5; } print(five());'; expected="5.0" },
    @{ name="31_fn_1arg"; src='fn dbl(x) { return x * 2; } print(dbl(8));'; expected="16.0" },
    @{ name="32_fn_2arg"; src='fn add(a, b) { return a + b; } print(add(11, 22));'; expected="33.0" },
    @{ name="33_fn_void"; src='fn noop() { } print(noop());'; expected="nil" },
    @{ name="34_fn_nested"; src='fn sq(x) { return x * x; } fn sumsq(a, b) { return sq(a) + sq(b); } print(sumsq(3, 4));'; expected="25.0" },
    @{ name="35_len_str"; src='print(len("abcdef"));'; expected="6.0" },
    @{ name="36_len_empty"; src='print(len(""));'; expected="0.0" },
    @{ name="37_type_num"; src='print(type(123));'; expected="number" },
    @{ name="38_type_bool"; src='print(type(false));'; expected="bool" },
    @{ name="39_type_str"; src='print(type("abc"));'; expected="string" },
    @{ name="40_type_nil"; src='print(type(nil));'; expected="nil" },
    @{ name="41_int_conv"; src='print(int(7.9));'; expected="7.0" },
    @{ name="42_float_conv"; src='print(float(9));'; expected="9.0" },
    @{ name="43_str_conv"; src='print(str(42));'; expected="42.0" },
    @{ name="44_abs"; src='print(abs(-42));'; expected="42.0" },
    @{ name="45_min"; src='print(min(12, 4));'; expected="4.0" },
    @{ name="46_max"; src='print(max(12, 4));'; expected="12.0" },
    @{ name="47_str_contains"; src='print(str_contains("omni-lang", "lang"));'; expected="true" },
    @{ name="48_str_trim"; src='print(str_trim("  hi  "));'; expected="hi" },
    @{ name="49_array_index"; src='let a = [10, 20, 30]; print(a[1]);'; expected="20.0" },
    @{ name="50_array_len"; src='let a = [1, 2, 3, 4]; print(len(a));'; expected="4.0" },
    @{ name="51_mod_decl"; src='mod m { let v = 77; print(v); }'; expected="77.0" }
)

$passed = 0
$failed = 0
foreach ($c in $cases) {
    $srcPath = Join-Path $tmpDir "$($c.name).omni"
    $objPath = Join-Path $tmpDir "$($c.name).o"
    Set-Content -Path $srcPath -Value $c.src -NoNewline
    $out = (& $compiler $srcPath $objPath --run 2>&1 | Out-String).Trim()
    if ($LASTEXITCODE -eq 0 -and $out -eq $c.expected) {
        $passed++
    } else {
        $failed++
        Write-Host "FAIL [$($c.name)]: expected '$($c.expected)', got '$out' (exit $LASTEXITCODE)"
    }
}

Remove-Item -Recurse -Force $tmpDir -ErrorAction SilentlyContinue
Write-Host "Manual 51-case suite: $passed passed, $failed failed"
if ($failed -gt 0) { exit 1 }

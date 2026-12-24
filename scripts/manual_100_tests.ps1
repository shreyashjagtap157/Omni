$ErrorActionPreference = "Continue"
$compiler = "target\debug\omni-compile.exe"
$tmpDir = Join-Path $env:TEMP "omni_manual_100"
New-Item -ItemType Directory -Force -Path $tmpDir | Out-Null

$cases = @(
    @{ name="001_hello"; src='print("Hello, Omni!");'; expected="Hello, Omni!" },
    @{ name="002_zero"; src='print(0);'; expected="0.0" },
    @{ name="003_pos_int"; src='print(12345);'; expected="12345.0" },
    @{ name="004_neg_int"; src='print(-99);'; expected="-99.0" },
    @{ name="005_float"; src='print(2.5);'; expected="2.5" },
    @{ name="006_sci"; src='print(1e3);'; expected="1000.0" },
    @{ name="007_true"; src='print(true);'; expected="true" },
    @{ name="008_false"; src='print(false);'; expected="false" },
    @{ name="009_nil"; src='print(nil);'; expected="nil" },
    @{ name="010_str_1"; src='print("a");'; expected="a" },
    @{ name="011_str_4"; src='print("omni");'; expected="omni" },
    @{ name="012_str_long"; src='print("safety-critical omni");'; expected="safety-critical omni" },
    @{ name="013_add"; src='print(1 + 2);'; expected="3.0" },
    @{ name="014_sub"; src='print(10 - 4);'; expected="6.0" },
    @{ name="015_mul"; src='print(7 * 8);'; expected="56.0" },
    @{ name="016_div"; src='print(45 / 9);'; expected="5.0" },
    @{ name="017_mod"; src='print(29 % 6);'; expected="5.0" },
    @{ name="018_prec1"; src='print(2 + 3 * 4);'; expected="14.0" },
    @{ name="019_prec2"; src='print(10 - 6 / 2);'; expected="7.0" },
    @{ name="020_prec3"; src='print(2 * 3 + 4 * 5);'; expected="26.0" },
    @{ name="021_paren1"; src='print((2 + 3) * (4 + 5));'; expected="45.0" },
    @{ name="022_unary_neg"; src='print(-(3 + 4));'; expected="-7.0" },
    @{ name="023_not_t"; src='print(!true);'; expected="false" },
    @{ name="024_not_f"; src='print(!false);'; expected="true" },
    @{ name="025_not_not"; src='print(!!true);'; expected="true" },
    @{ name="026_eq_num"; src='print(8 == 8);'; expected="true" },
    @{ name="027_ne_num"; src='print(8 != 9);'; expected="true" },
    @{ name="028_lt_num"; src='print(3 < 7);'; expected="true" },
    @{ name="029_le_num"; src='print(7 <= 7);'; expected="true" },
    @{ name="030_gt_num"; src='print(9 > 4);'; expected="true" },
    @{ name="031_ge_num"; src='print(4 >= 4);'; expected="true" },
    @{ name="032_eq_bool"; src='print(true == true);'; expected="true" },
    @{ name="033_ne_bool"; src='print(true != false);'; expected="true" },
    @{ name="034_eq_nil"; src='print(nil == nil);'; expected="true" },
    @{ name="035_let_1"; src='let x = 10; print(x);'; expected="10.0" },
    @{ name="036_let_2"; src='let a = 3; let b = 4; print(a + b);'; expected="7.0" },
    @{ name="037_let_3"; src='let a = 2; let b = a * a; let c = b * b; print(c);'; expected="16.0" },
    @{ name="038_if_t"; src='if true { print(1); } else { print(2); }'; expected="1.0" },
    @{ name="039_if_f"; src='if false { print(1); } else { print(2); }'; expected="2.0" },
    @{ name="040_if_cmp"; src='let x = 15; if x >= 10 { print(1); } else { print(0); }'; expected="1.0" },
    @{ name="041_if_nest"; src='let x = 5; if x > 0 { if x < 10 { print(1); } else { print(2); } } else { print(3); }'; expected="1.0" },
    @{ name="042_fn_0"; src='fn one() { return 1; } print(one());'; expected="1.0" },
    @{ name="043_fn_1"; src='fn inc(x) { return x + 1; } print(inc(41));'; expected="42.0" },
    @{ name="044_fn_2"; src='fn sub(a, b) { return a - b; } print(sub(10, 3));'; expected="7.0" },
    @{ name="045_fn_3"; src='fn sum3(a, b, c) { return a + b + c; } print(sum3(1, 2, 3));'; expected="6.0" },
    @{ name="046_fn_void"; src='fn v() { } print(v());'; expected="nil" },
    @{ name="047_fn_chain"; src='fn f(x) { return x + 2; } fn g(x) { return f(x) * 3; } print(g(4));'; expected="18.0" },
    @{ name="048_len_0"; src='print(len(""));'; expected="0.0" },
    @{ name="049_len_5"; src='print(len("hello"));'; expected="5.0" },
    @{ name="050_len_10"; src='print(len("0123456789"));'; expected="10.0" },
    @{ name="051_type_num"; src='print(type(1));'; expected="number" },
    @{ name="052_type_flt"; src='print(type(1.5));'; expected="number" },
    @{ name="053_type_bool"; src='print(type(true));'; expected="bool" },
    @{ name="054_type_str"; src='print(type("x"));'; expected="string" },
    @{ name="055_type_nil"; src='print(type(nil));'; expected="nil" },
    @{ name="056_int_pos"; src='print(int(4.9));'; expected="4.0" },
    @{ name="057_int_neg"; src='print(int(-4.9));'; expected="-4.0" },
    @{ name="058_int_bool"; src='print(int(true));'; expected="1.0" },
    @{ name="059_float_int"; src='print(float(12));'; expected="12.0" },
    @{ name="060_str_num"; src='print(str(99));'; expected="99.0" },
    @{ name="061_str_bool"; src='print(str(false));'; expected="false" },
    @{ name="062_str_nil"; src='print(str(nil));'; expected="nil" },
    @{ name="063_abs_neg"; src='print(abs(-25));'; expected="25.0" },
    @{ name="064_abs_pos"; src='print(abs(25));'; expected="25.0" },
    @{ name="065_min_1"; src='print(min(10, 20));'; expected="10.0" },
    @{ name="066_min_2"; src='print(min(-5, 5));'; expected="-5.0" },
    @{ name="067_max_1"; src='print(max(10, 20));'; expected="20.0" },
    @{ name="068_max_2"; src='print(max(-5, 5));'; expected="5.0" },
    @{ name="069_str_concat"; src='print(str_concat("om", "ni"));'; expected="omni" },
    @{ name="070_str_trim"; src='print(str_trim("  abc  "));'; expected="abc" },
    @{ name="071_str_contains_t"; src='print(str_contains("abcdef", "cd"));'; expected="true" },
    @{ name="072_str_contains_f"; src='print(str_contains("abcdef", "xy"));'; expected="false" },
    @{ name="073_str_slice"; src='print(str_slice("abcdef", 1, 4));'; expected="bcd" },
    @{ name="074_arr_0"; src='let a = [10, 20, 30]; print(a[0]);'; expected="10.0" },
    @{ name="075_arr_1"; src='let a = [10, 20, 30]; print(a[1]);'; expected="20.0" },
    @{ name="076_arr_2"; src='let a = [10, 20, 30]; print(a[2]);'; expected="30.0" },
    @{ name="077_arr_len"; src='let a = [1, 2, 3, 4, 5]; print(len(a));'; expected="5.0" },
    @{ name="078_arr_empty"; src='let a = []; print(len(a));'; expected="0.0" },
    @{ name="079_mod_1"; src='mod m { let x = 11; print(x); }'; expected="11.0" },
    @{ name="080_mod_nest"; src='mod a { mod b { let y = 22; print(y); } }'; expected="22.0" }
)

# Add 20 programmatic arithmetic cases to reach 100 total
for ($k = 81; $k -le 100; $k++) {
    $val = $k * 2 + 1
    $cases += @{ name=("case_{0:D3}" -f $k); src="let n = $k; print(n * 2 + 1);"; expected="$val.0" }
}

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
Write-Host "Manual 100-case suite: $passed passed, $failed failed"
if ($failed -gt 0) { exit 1 }

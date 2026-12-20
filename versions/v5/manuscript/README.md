# Why Hardin's width-three recurrence starts at height eight. Extending the enumeration of Dougherty-Bliss et al. for Hardin's width-two recurrence and Mathar's series


Haobo Ma and Wenlin Zhang, 17 December 2026. [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).

## Build the note

Run `tectonic note.tex` with Tectonic 0.17.0, or run `pdflatex note.tex` twice. The bibliography is in the source. For a fixed PDF date use `SOURCE_DATE_EPOCH=1797465600`.

## Count the arrays

The proofs in the note work for all stated heights. The optional checker uses Rust 2021 and the standard library.

```sh
rustc --edition=2021 -O -C overflow-checks=yes check.rs -o check
./check
```

The checker enumerates all fillings of rectangles with at most 18 cells at widths two and three, including the empty rectangles. It checks the joint distribution of the numbers of changes at width two through height 9. It also tests every width-three pair against the continuation classes in Section 3.

## Verify the recurrences

For widths 3 through 7 each line of `coefficients.txt` contains k, the last excluded height h, and the signed integer coefficients q₁ through q_d in increasing lag order. These are Hardin's first empirical recurrences in [A206982 through A206986](https://github.com/oeis/oeisdata/tree/7d95608e7c94f8570f34ba7b8b77a32e1aad2c60/seq/A206), line 8 of each entry. The sign convention is T(n,k) = Σ qⱼ T(n−j,k).

The checker tests every possible triple of legal rows. It counts completions of each first pair by exact integer addition and verifies the full zero vector at h+1. This identity propagates by the linear map in Section 4. The preceding vector gives the stated discrepancy. The ordinary generating series starts at height 1. Polynomial division modulo 1009 gives the final nonzero constants in the table, with the numerator first and no monic normalization. The integer counts use 20 base-10⁹ digits, with an assertion on the final carry. Run with overflow checks as above.

As a separate comparison the checker computes the counts and tests the recurrences through height 210. It also tests the two stated generating functions at widths 2 and 3 through degree 210. To compare all 1,260 positive-height values with R. H. Hardin's tables, run

```sh
curl -fsSL https://oeis.org/A206981/b206981.txt -o b206981.txt
curl -fsSL https://oeis.org/A206982/b206982.txt -o b206982.txt
curl -fsSL https://oeis.org/A206983/b206983.txt -o b206983.txt
curl -fsSL https://oeis.org/A206984/b206984.txt -o b206984.txt
curl -fsSL https://oeis.org/A206985/b206985.txt -o b206985.txt
curl -fsSL https://oeis.org/A206986/b206986.txt -o b206986.txt
./check b206981.txt b206982.txt b206983.txt b206984.txt b206985.txt b206986.txt
```

The SHA-256 digests of the six tables are

```
92820d5544b909ba3e5920c463758a2cb4843e3888db7460fd63f281fda03b2b  b206981.txt
54b8e290b62822b710a8e6a1c8c2bd28a98fb5e01e1b33b861f007e6ddb2ee17  b206982.txt
e0fedee894e925651b4685dbaf49ed5d1d88593f7c791135d85ab13486740468  b206983.txt
01b3411f8947683b2ad49e07c251d35634951b0ae3de5646e48f6371f0a5d810  b206984.txt
a166d50cbaea08a1edb48f22263781f6029f395d95db6685155f946359cdb35e  b206985.txt
d4a63f1a5aa6a3b2cd6e46c97acb9eff453493414f4673cb114ec03fb9920bb8  b206986.txt
```

## Mathematical scope

[Jarosciak’s theorem rt_main_511aaa06](https://joe0.com/oeis/A206981/A206981.lean) covers the first three literal counts and the recurrence at width two from height four. The [Lean theorem HardinWidthTwoRecurrence.result](https://github.com/the-omega-institute/trureturing/blob/e277c80d045570daf43bd03b4e313f7ce457b4e2/D5/S1/Words/AdmissibleWords/HardinWidthTwoRecurrence.lean#L185-L235) covers the same recurrence and the series identity after multiplication by its denominator in the ring of integer formal power series. Its private lemma `array_count` gives the unweighted enumeration at positive heights. The latter source uses Lean 4.35.0 and mathlib 56a005855ea17e0b0958f73ec801ae140b0a1679.

The refined enumeration, the shifts, the weighted orders, and the width-three class argument have written proofs. The height-six equality and the height-seven exception correspond to coefficients 0 and 16 in degrees six and seven of the width-three numerator. Theorem 5 and Corollary 6 use the finite identities described above.

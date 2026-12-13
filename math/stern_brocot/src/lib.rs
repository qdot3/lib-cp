use std::cmp::Ordering;
use std::marker::PhantomData;

pub struct SternBrocot<T>(PhantomData<T>);

macro_rules! uint_impl {
    ($( $t:ty )*) => {$(
        impl SternBrocot<$t> {
            /// # Time complexity
            ///
            /// O(log max)
            pub fn calc(mut cmp: impl FnMut([$t; 2]) -> Ordering, max: $t) -> [[$t; 2]; 2] {
                // Stern-Brocot Tree 上で二分探索する
                let mut l = [0, 1]; // 0/1
                let mut r = [1, 0]; // 1/0

                let midpoint =
                    |l: [$t; 2], r: [$t; 2]| Some([l[0].checked_add(r[0])?, l[1].checked_add(r[1])?]);

                // ３ステップ進むと、`l`と`r`の分母と分子がそれぞれ倍以上になるので、対数時間で収束する
                while let Some(mut c) = midpoint(l, r).filter(|c| c[0].max(c[1]) <= max) {
                    let dir = cmp(c);
                    let mut x: [$t; 2] = match dir {
                        Ordering::Less => l,
                        Ordering::Greater => r,
                        Ordering::Equal => return [c, c],
                    };

                    let mut d = 0;
                    for _ in 0..x[0].max(x[1]).leading_zeros() {
                        x = [x[0] << 1, x[1] << 1];
                        if midpoint(c, x).is_some_and(|c| c[0].max(c[1]) <= max && cmp(c) == dir) {
                            d += 1;
                        } else {
                            break;
                        }
                    }
                    for _ in 0..d {
                        x = [x[0] >> 1, x[1] >> 1];
                        if let Some(cc) = midpoint(c, x).filter(|&c| c[0].max(c[1]) <= max && cmp(c) == dir) {
                            c = cc;
                        }
                    }

                    if dir.is_lt() {
                        r = c;
                    } else {
                        l = c;
                    }
                }

                [l, r]
            }
        }
    )*}
}
uint_impl! { u32 u64 u128 usize }

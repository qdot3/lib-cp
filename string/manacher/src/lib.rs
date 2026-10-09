pub struct Palindrome {
    diameter: Vec<usize>,
}

impl Palindrome {
    /// 回文について、中心ごとの最大直径を求める
    ///
    /// O(N)
    pub fn new<T: Eq>(text: &[T]) -> Self {
        // text.len() が usize::MAX になるとバグる
        if std::mem::size_of::<T>() == 0 {
            return Self {
                diameter: Vec::from_iter((0..text.len()).map(|i| i.min(text.len() - i - 1))),
            };
        }
        if text.is_empty() {
            return Self {
                diameter: Vec::new(),
            };
        }

        let mut radius = Vec::with_capacity(text.len() * 2);
        radius.push(1);

        // 仮想的にダミー文字を追加する。開区間 [l, r) が回分
        let mut l = 0;
        let mut r = 1;
        for c in 1..text.len() * 2 {
            // 半径の最小値 +1
            let mut rc = (r - c).max(1);
            rc = rc.min(radius[l + rc - 1] + 1);

            // 半径の最大値 +1
            while matches!(
               (text.get(c.wrapping_sub(rc) / 2), text.get((c + rc - 1) / 2)),
               (Some(a), Some(b)) if a == b
            ) {
                rc += 1;
            }
            // 両端ダミー文字を追加する
            rc += rc & c & 1;
            radius.push(rc - 1);

            if c + rc > r {
                (l, r) = (c - (rc - 1), c + rc)
            }
        }

        Self { diameter: radius }
    }

    /// 左から`i`番目の中心位置の回文の直径を得る
    ///
    /// O(1)
    pub fn diameter(&self, i: usize) -> Option<usize> {
        self.diameter.get(i + 1).copied()
    }
}

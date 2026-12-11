use csr2::{Directed, OutEdge, CSR};

pub struct SCC {
    scc: Vec<usize>,
    partition: Vec<usize>,
}

impl SCC {
    #[must_use]
    pub fn new<W>(csr: &CSR<W, Directed>) -> Self {
        const UNVISITED: usize = usize::MAX;
        const REMOVED: usize = usize::MAX - 1;

        let mut stack = Vec::with_capacity(csr.num_nodes());
        let mut ord_low = vec![(UNVISITED, UNVISITED); csr.num_nodes()];

        let mut scc = Vec::with_capacity(csr.num_nodes());
        let mut partition = Vec::with_capacity(csr.num_nodes());

        let mut order = 0;
        let mut cursor = csr.num_nodes();
        for i in 0..csr.num_nodes() {
            if ord_low[i].0 != UNVISITED {
                continue;
            }

            stack.push((i, i, 0));
            ord_low[i] = (order, order);
            order += 1;
            scc.push(i);

            while let Some((v, p, nth)) = stack.pop() {
                if let Some(OutEdge { target: c, .. }) = csr.nth_edge(v, nth) {
                    stack.push((v, p, nth + 1));

                    if ord_low[c].0 == UNVISITED {
                        // 前進辺
                        ord_low[c] = (order, order);
                        order += 1;
                        scc.push(c);

                        stack.push((c, v, 0));
                    } else if ord_low[c].0 != REMOVED {
                        // 後退辺でループ検知
                        ord_low[v].1 = ord_low[v].1.min(ord_low[c].0)
                    } else {
                        // 横断辺で結ばれた SCC 間に順序はない
                    }
                } else {
                    // 帰りがけに親の low を最小値更新する。
                    ord_low[p].1 = ord_low[p].1.min(ord_low[v].1);

                    if ord_low[v].0 == ord_low[v].1 {
                        // `v` is the representative node of the scc

                        partition.push(cursor);
                        while let Some(u) = scc.pop() {
                            ord_low[u].0 = REMOVED;

                            cursor -= 1;
                            let i = cursor - scc.len();
                            scc.spare_capacity_mut()[i].write(u);

                            if u == v {
                                break;
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(cursor, 0);

        // SAFETY: all elements have been initialized
        unsafe { scc.set_len(csr.num_nodes()) };
        partition.push(0);

        Self { scc, partition }
    }

    #[must_use]
    pub const fn len(&self) -> usize {
        self.partition.len() - 1
    }

    #[must_use]
    pub fn topological_iter(&self) -> impl DoubleEndedIterator<Item = &[usize]> {
        self.partition
            .windows(2)
            .rev()
            .map(|w| &self.scc[w[1]..w[0]])
    }
}

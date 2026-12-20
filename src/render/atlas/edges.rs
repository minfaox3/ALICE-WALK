//! Sprite boundaries in the original 1536 × 1024 sheets.
use super::{EdgeParts, Sheet};

impl EdgeParts {
    pub(in crate::render) fn load(edges: &Sheet, vaults: &Sheet) -> Self {
        let hang_top = [
            edges.rect(110, 0, 451, 316),
            edges.rect(582, 0, 940, 313),
            edges.rect(1080, 0, 1441, 320),
            vaults.rect(113, 0, 452, 313),
            vaults.rect(600, 0, 932, 311),
        ];
        let hang_bottom = [
            edges.rect(110, 289, 451, 505),
            edges.rect(582, 287, 940, 505),
            edges.rect(1080, 292, 1441, 505),
            vaults.rect(113, 285, 452, 507),
            vaults.rect(600, 284, 932, 507),
        ];
        let vault = [
            edges.rect(95, 512, 438, 1002),
            edges.rect(586, 512, 920, 1002),
            edges.rect(1083, 512, 1460, 995),
            vaults.rect(1090, 0, 1420, 492),
            vaults.rect(108, 512, 422, 1020),
            vaults.rect(588, 512, 965, 1018),
            vaults.rect(1095, 512, 1451, 974),
        ];
        Self {
            hang_top,
            hang_bottom,
            vault,
        }
    }
}

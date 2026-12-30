use super::Haushalt;
impl Haushalt {
    pub fn koffer(&self) -> bool {
        self.koffer
    }
    pub fn gepackt(&self) -> u32 {
        self.gepackt
    }
    pub fn zieht_fort(&self) -> bool {
        self.zieht_fort
    }
    pub fn packen(&mut self, heute: u32) {
        (self.koffer, self.gepackt) = (true, heute);
    }
    pub fn auspacken(&mut self) {
        self.koffer = false;
    }
    pub(crate) fn fortziehen(&mut self) {
        self.zieht_fort = true;
    }
}

#[test]
fn auch_nach_dem_auspacken_bleibt_der_tag_bekannt() {
    let mut h = Haushalt::neu(1, "Berg", None, 0);
    h.packen(3);
    h.auspacken();
    assert!(!h.koffer() && h.gepackt() == 3 && !h.zieht_fort());
    h.packen(5);
    h.fortziehen();
    assert!(h.koffer() && h.gepackt() == 5 && h.zieht_fort());
}

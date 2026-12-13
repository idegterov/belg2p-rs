//! Internal sound inventory and flags corresponding to upstream Huk.java.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Base { A, B, V, Beta, H, G, D, E, Dzh, Dz, Zh, Z, I, K, L, M, LabiodentalM, N, O, P, R, S, T, U, ShortU, F, Kh, Ts, Ch, Sh, Y, J }
impl Base {
    pub const fn symbol(self) -> &'static str {
        use Base::*;
        match self { A=>"а", B=>"б", V=>"в", Beta=>"β", H=>"г", G=>"ґ", D=>"д", E=>"э", Dzh=>"дж", Dz=>"дз", Zh=>"ж", Z=>"з", I=>"і", K=>"к", L=>"л", M=>"м", LabiodentalM=>"ɱ", N=>"н", O=>"о", P=>"п", R=>"р", S=>"с", T=>"т", U=>"у", ShortU=>"ў", F=>"ф", Kh=>"х", Ts=>"ц", Ch=>"ч", Sh=>"ш", Y=>"ы", J=>"j" }
    }
    pub const fn vowel(self) -> bool { matches!(self, Self::A|Self::E|Self::I|Self::O|Self::U|Self::Y) }
    pub const fn sonorant(self) -> bool { matches!(self, Self::R|Self::L|Self::M|Self::N|Self::V|Self::Beta|Self::LabiodentalM|Self::ShortU|Self::J) }
    pub const fn voiced_pair(self) -> bool { matches!(self, Self::B|Self::D|Self::Dz|Self::Z|Self::Zh|Self::Dzh|Self::H|Self::G) }
    pub const fn voiceless(self) -> bool { matches!(self, Self::P|Self::T|Self::Ts|Self::S|Self::Sh|Self::Ch|Self::Kh|Self::K|Self::F) }
}
pub const PREFIX: u8=1;
pub const ROOT: u8=2;
pub const WORD: u8=4;
pub const HYPHEN: u8=8;
pub const PREPOSITION: u8=16;
pub const APOSTROPHE: u8=32;
pub const ASSIMILATED_SOFT: u8=1;
pub const MARKED_SOFT: u8=2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sound {
    pub source: String,
    pub base: Base,
    pub softness: u8,
    pub stress: bool,
    pub reduced: bool,
    pub boundary_after: u8,
    pub word_index: usize,
}
impl Sound {
    pub fn full_symbol(&self) -> Result<String, &'static str> {
        use Base::*;
        let b = self.base;
        if b == J && self.softness != MARKED_SOFT { return Err("j must have marked softness"); }
        if self.softness != 0 && matches!(b, Dzh|Zh|LabiodentalM|R|ShortU|Ch|Sh|Y) { return Err("invalid soft sound"); }
        if self.reduced && b == A { return Ok("ɐ".into()); }
        if self.reduced && b == Y { return Ok("ə".into()); }
        let mut s = b.symbol().to_owned();
        if self.softness != 0 && matches!(b, B|V|Beta|H|G|D|Dz|Z|K|L|M|N|P|S|T|F|Kh|Ts) { s.push('ь'); }
        Ok(s)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn inventory_and_flags() {
        let mut s = Sound { source:"дз".into(), base:Base::Dz, softness:MARKED_SOFT, stress:false, reduced:false, boundary_after:WORD|PREPOSITION, word_index:0 };
        assert_eq!(s.full_symbol().unwrap(), "дзь");
        s.base=Base::R; assert!(s.full_symbol().is_err());
        s.base=Base::J; assert_eq!(s.full_symbol().unwrap(), "j");
        s.base=Base::A; s.softness=0; s.reduced=true; assert_eq!(s.full_symbol().unwrap(), "ɐ");
    }
}

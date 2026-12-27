use cantrip_api::*;
use cantrip_mechanics::megamorph;
use cantrip_oracle as oracle;

/// "This creature can't be blocked" (CR 509.1b), once it is face up (CR 708.2a). Megamorph {U} (CR 702.37b): turned up it gets a
/// +1/+1 counter.
pub static CARD: CardDef = CardDef {
    ways: &[megamorph::way(Cost::mana(mana("{U}")), "Megamorph {U}")],
    ..oracle::GUDUL_LURKER
};

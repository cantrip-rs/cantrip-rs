use cantrip_api::*;
use cantrip_mechanics::{devoid, kicker};
use cantrip_oracle as oracle;

/// Kicker {2}{C} (CR 702.33, 107.4c).
const KICKER: ManaCost = mana("{2}{C}");
const HASTE: u128 = Keywords::of(&[Keyword::Haste]).0;

/// "If this creature was kicked, it enters with two +1/+1 counters and a trample counter on it and with haste" (CR 702.33d, 614.1c,
/// 122.1b): a creature put onto the battlefield without being cast was never kicked and enters bare.
fn enters_stronger_if_kicked(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    if g.obj(entering.object).kicked > 0 {
        entering.counters[CounterKind::Trample as usize] += 1;
    }
    kicker::enters_with_plus_one_counters_and_keywords_if_kicked::<2, HASTE>(g, entering)
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    kicker: kicker(KICKER),
    enters: Some(enters_stronger_if_kicked),
    ..oracle::VOIDPOUNCER
};

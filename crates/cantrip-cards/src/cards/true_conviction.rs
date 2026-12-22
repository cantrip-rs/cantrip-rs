use cantrip_api::*;
use cantrip_mechanics::statics::{have_double_strike, have_lifelink, your_creatures};
use cantrip_oracle as oracle;

/// Layer 6 grant of both keywords: double strike (CR 702.4) and lifelink (CR 702.15), each granted by the same static ability.
fn have_double_strike_and_lifelink(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    have_double_strike(view, source, chars);
    have_lifelink(view, source, chars);
}

/// "Creatures you control have double strike and lifelink." A static ability (CR 604.1) that grants keywords in layer 6 (CR 613.1f).
/// It applies at any moment to whatever its text indicates (CR 611.3a), for as long as the Conviction is on the battlefield (CR 611.3b),
/// to creatures under its controller's control (CR 109.5).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        your_creatures,
        have_double_strike_and_lifelink,
        "Creatures you control have double strike and lifelink.",
    )],
    ..oracle::TRUE_CONVICTION
};

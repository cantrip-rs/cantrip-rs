use cantrip_api::*;
use cantrip_mechanics::{effects, statics};
use cantrip_oracle as oracle;

/// "This creature doesn't untap during your untap step" (CR 502.3, 611.3a): the creature's own static ability, on itself only.
/// "{1}{S}: Untap this creature" (CR 701.26b, 107.4h): the ability's source, with {S} paid by one mana from a snow source.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, statics::itself, statics::does_not_untap, "This creature doesn't untap during your untap step.")],
    abilities: &[ability(cost("{1}{S}"), effects::untap_self, "{1}{S}: Untap this creature. ({S} can be paid with one mana from a snow source.)")],
    ..oracle::PHYREXIAN_IRONFOOT
};

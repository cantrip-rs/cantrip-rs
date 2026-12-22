use cantrip_api::*;
use cantrip_mechanics::statics::{attacks_each_combat_if_able, itself};
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "This creature attacks each combat if able." (CR 508.1d): the forced-attack static, applied to this creature alone.
/// "{1}{S}: This creature gets +1/+0 until end of turn." (CR 611.2a, 613.4c): one continuous effect from this creature per
/// activation, so two activations stack; the toughness is unchanged.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{S}"), effects::this_gets::<1, 0>, "{1}{S}: This creature gets +1/+0 until end of turn. ({S} can be paid with one mana from a snow source.)")],
    statics: &[static_ability(Layer::Ability, itself, attacks_each_combat_if_able, "This creature attacks each combat if able.")],
    ..oracle::PHYREXIAN_SNOWCRUSHER
};

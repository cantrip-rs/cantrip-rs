use cantrip_api::*;
use cantrip_mechanics::statics::{grant_delayed_ability, itself_while_you_control_a};
use cantrip_mechanics::triggers::CREATURE_YOU_CONTROL_DIES;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "As long as you control a Cleric, this artifact has 'Whenever a creature you control dies, each opponent loses 1 life and you
/// gain 1 life.'" (CR 613.1f, 608.2): the ability is granted to this artifact only (`itself_while_you_control_a`), and it is the
/// card's delayed ability 0 (`grant_delayed_ability`). The creature sacrificed to the cost is a creature that dies (CR 701.21a).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}").and(TAP).and(sacrifice(1, targets::filters::creature)),
        effects::draw_a_card,
        "{2}, {T}, Sacrifice a creature: Draw a card.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        itself_while_you_control_a::<{ lands::sub(Subtype::Cleric) }>,
        grant_delayed_ability,
        "As long as you control a Cleric, this artifact has \"Whenever a creature you control dies, each opponent loses 1 life and you gain 1 life.\"",
    )],
    delayed: &[triggered(
        CREATURE_YOU_CONTROL_DIES,
        effects::each_opponent_loses_1_life_you_gain_1,
        "Whenever a creature you control dies, each opponent loses 1 life and you gain 1 life.",
    )],
    ..oracle::RELIC_VIAL
};

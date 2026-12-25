use cantrip_api::*;
use cantrip_mechanics::effects::plus_one_counter_on_this;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_mechanics::{lands, mana};
use cantrip_oracle as oracle;

/// "{2}{R}{G}: Until end of turn, this land becomes a 3/3 red and green Elemental creature with "Whenever this creature attacks, put
/// a +1/+1 counter on it." It's still a land." (CR 613.1d, 613.1f, 613.4b): the triggered ability the card's delayed list holds is
/// granted for the turn (CR 613.1f); the counter it puts stays on the land after the turn (CR 122.1).
fn becomes_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let colors = ColorSet(ColorSet::of(Color::Red).0 | ColorSet::of(Color::Green).0);
    let ability = Some(AbilityRef::delayed(item.ability.card, 0));
    lands::becomes_creature_with_ability_until_end_of_turn(g, item, (3, 3), colors, Subtype::Elemental, Keywords::NONE, ability);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::Red, Color::Green]), "{T}: Add {R} or {G}."),
        ability(cost("{2}{R}{G}"), becomes_creature, "{2}{R}{G}: Until end of turn, this land becomes a 3/3 red and green Elemental creature with \"Whenever this creature attacks, put a +1/+1 counter on it.\" It's still a land."),
    ],
    delayed: &[triggered(THIS_ATTACKS, plus_one_counter_on_this, "Whenever this creature attacks, put a +1/+1 counter on it.")],
    ..oracle::RAGING_RAVINE
};

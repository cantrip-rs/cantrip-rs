use cantrip_api::*;
use cantrip_mechanics::{effects, lands, mana};
use cantrip_oracle as oracle;

/// "{2}{U}{R}: Until end of turn, this land becomes a 1/4 blue and red Elemental creature with "{0}: Switch this creature's power
/// and toughness until end of turn." It's still a land." (CR 613.1d, 613.1f, 613.4b).
fn becomes_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let colors = ColorSet(ColorSet::of(Color::Blue).0 | ColorSet::of(Color::Red).0);
    let ability = Some(AbilityRef::delayed(item.ability.card, 0));
    lands::becomes_creature_with_ability_until_end_of_turn(g, item, (1, 4), colors, Subtype::Elemental, Keywords::NONE, ability);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::Blue, Color::Red]), "{T}: Add {U} or {R}."),
        ability(cost("{2}{U}{R}"), becomes_creature, "{2}{U}{R}: Until end of turn, this land becomes a 1/4 blue and red Elemental creature with \"{0}: Switch this creature's power and toughness until end of turn.\" It's still a land."),
    ],
    delayed: &[ability(cost("{0}"), effects::switch_this_power_and_toughness, "{0}: Switch this creature's power and toughness until end of turn.")],
    ..oracle::WANDERING_FUMAROLE
};

use cantrip_api::*;
use cantrip_mechanics::{lands, mana, pump};
use cantrip_oracle as oracle;

/// "{X}: This creature gets +X/+0 until end of turn." (CR 107.3, 613.1f): the ability the land is given for the turn, with X
/// announced as it is activated. The creature is the one it is on (CR 608.2).
fn pump_power_by_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    pump(g, item.object, item.object, item.x as i32, 0);
    Ok(())
}

/// "{1}{B}{R}: Until end of turn, this land becomes a 2/2 black and red Elemental creature with "{X}: This creature gets +X/+0
/// until end of turn." It's still a land." (CR 613.1d, 613.1f, 613.4b): the ability the card's delayed list holds is granted for
/// the turn (CR 613.1f).
fn becomes_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let colors = ColorSet(ColorSet::of(Color::Black).0 | ColorSet::of(Color::Red).0);
    let ability = Some(AbilityRef::delayed(item.ability.card, 0));
    lands::becomes_creature_with_ability_until_end_of_turn(g, item, (2, 2), colors, Subtype::Elemental, Keywords::NONE, ability);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::Black, Color::Red]), "{T}: Add {B} or {R}."),
        ability(cost("{1}{B}{R}"), becomes_creature, "{1}{B}{R}: Until end of turn, this land becomes a 2/2 black and red Elemental creature with \"{X}: This creature gets +X/+0 until end of turn.\" It's still a land."),
    ],
    delayed: &[ability(cost("{X}"), pump_power_by_x, "{X}: This creature gets +X/+0 until end of turn.")],
    ..oracle::LAVACLAW_REACHES
};

use cantrip_api::*;
use cantrip_mechanics::{lands, mana};
use cantrip_oracle as oracle;

/// "{1}{W}{B}: Until end of turn, this land becomes a 2/3 white and black Elemental creature with lifelink. It's still a land." (CR 613.1d, 613.4b).
fn becomes_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let colors = ColorSet(ColorSet::of(Color::White).0 | ColorSet::of(Color::Black).0);
    lands::becomes_creature_until_end_of_turn(g, item, (2, 3), colors, Subtype::Elemental, Keywords::of(&[Keyword::Lifelink]));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::White, Color::Black]), "{T}: Add {W} or {B}."),
        ability(cost("{1}{W}{B}"), becomes_creature, "{1}{W}{B}: Until end of turn, this land becomes a 2/3 white and black Elemental creature with lifelink. It's still a land."),
    ],
    ..oracle::SHAMBLING_VENT
};

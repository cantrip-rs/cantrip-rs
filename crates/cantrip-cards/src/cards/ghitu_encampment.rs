use cantrip_api::*;
use cantrip_mechanics::{lands, mana};
use cantrip_oracle as oracle;

/// "{1}{R}: This land becomes a 2/1 red Warrior creature with first strike until end of turn. It's still a land." (CR 613.1d, 613.4b).
fn becomes_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::becomes_creature_until_end_of_turn(g, item, (2, 1), ColorSet::of(Color::Red), Subtype::Warrior, Keywords::of(&[Keyword::FirstStrike]));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add(Mana::R), "{T}: Add {R}."),
        ability(cost("{1}{R}"), becomes_creature, "{1}{R}: This land becomes a 2/1 red Warrior creature with first strike until end of turn. It's still a land. (It deals combat damage before creatures without first strike.)"),
    ],
    ..oracle::GHITU_ENCAMPMENT
};

use cantrip_api::*;
use cantrip_mechanics::{lands, mana};
use cantrip_oracle as oracle;

/// "{1}{U}: This land becomes a 2/1 blue Faerie creature with flying until end of turn. It's still a land." (CR 613.1d, 613.4b).
fn becomes_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::becomes_creature_until_end_of_turn(g, item, (2, 1), ColorSet::of(Color::Blue), Subtype::Faerie, Keywords::of(&[Keyword::Flying]));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add(Mana::U), "{T}: Add {U}."),
        ability(cost("{1}{U}"), becomes_creature, "{1}{U}: This land becomes a 2/1 blue Faerie creature with flying until end of turn. It's still a land."),
    ],
    ..oracle::FAERIE_CONCLAVE
};

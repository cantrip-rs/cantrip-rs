use cantrip_api::*;
use cantrip_mechanics::{lands, mana};
use cantrip_oracle as oracle;

/// "{1}{G}: This land becomes a 3/3 green Ape creature with trample until end of turn. It's still a land." (CR 613.1d, 613.4b).
fn becomes_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::becomes_creature_until_end_of_turn(g, item, (3, 3), ColorSet::of(Color::Green), Subtype::Ape, Keywords::of(&[Keyword::Trample]));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add(Mana::G), "{T}: Add {G}."),
        ability(cost("{1}{G}"), becomes_creature, "{1}{G}: This land becomes a 3/3 green Ape creature with trample until end of turn. It's still a land. (It can deal excess combat damage to the player or planeswalker it's attacking.)"),
    ],
    ..oracle::TREETOP_VILLAGE
};

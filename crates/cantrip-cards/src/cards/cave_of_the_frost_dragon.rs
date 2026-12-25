use cantrip_api::*;
use cantrip_mechanics::{lands, mana};
use cantrip_oracle as oracle;

/// "{4}{W}: This land becomes a 3/4 white Dragon creature with flying until end of turn. It's still a land." (CR 613.1d, 613.4b).
fn becomes_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::becomes_creature_until_end_of_turn(g, item, (3, 4), ColorSet::of(Color::White), Subtype::Dragon, Keywords::of(&[Keyword::Flying]));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped_if_two_or_more_other_lands),
    abilities: &[
        mana_ability(TAP, add(Mana::W), "{T}: Add {W}."),
        ability(cost("{4}{W}"), becomes_creature, "{4}{W}: This land becomes a 3/4 white Dragon creature with flying until end of turn. It's still a land."),
    ],
    ..oracle::CAVE_OF_THE_FROST_DRAGON
};

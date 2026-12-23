use cantrip_api::*;
use cantrip_mechanics::{lands, mana};
use cantrip_oracle as oracle;

/// "{1}{W}: This land becomes a 1/5 white Soldier creature until end of turn. It's still a land." (CR 613.1d, 613.4b).
fn becomes_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::becomes_creature_until_end_of_turn(g, item, (1, 5), ColorSet::of(Color::White), Subtype::Soldier, Keywords::NONE);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add(Mana::W), "{T}: Add {W}."),
        ability(cost("{1}{W}"), becomes_creature, "{1}{W}: This land becomes a 1/5 white Soldier creature until end of turn. It's still a land."),
    ],
    ..oracle::FORBIDDING_WATCHTOWER
};

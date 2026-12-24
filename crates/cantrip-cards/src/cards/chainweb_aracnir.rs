use cantrip_api::*;
use cantrip_mechanics::{effects, escape, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::this_deals_damage_equal_to_its_power_to_first_target,
        "When this creature enters, it deals damage equal to its power to target creature with flying an opponent controls.",
    )
    .targets(&[targets::CREATURE_WITH_FLYING_AN_OPPONENT_CONTROLS])],
    ways: &[escape::way(mana("{3}{G}{G}"), 4, "Escape—{3}{G}{G}, Exile four other cards from your graveyard")],
    enters: Some(escape::escapes_with::<3>),
    ..oracle::CHAINWEB_ARACNIR
};

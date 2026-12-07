use cantrip_api::*;
use cantrip_mechanics::tokens::{self, LANDER};
use cantrip_mechanics::{replacements, triggers::YOU_ATTACK_A_PLAYER};
use cantrip_oracle as oracle;

/// "Whenever you attack a player, create a Lander token." (CR 508.1m): once for each player attacked (the ruling).
fn lander(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_lander(g, item.controller)
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacements::LANDS_YOU_CONTROL_ENTER_UNTAPPED],
    abilities: &[triggered(YOU_ATTACK_A_PLAYER, lander, "Whenever you attack a player, create a Lander token.")],
    ..oracle::HORIZON_EXPLORER
};

pub static EXTRA: &[&CardDef] = &[&LANDER];

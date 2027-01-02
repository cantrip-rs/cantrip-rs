use cantrip_api::*;
use cantrip_mechanics::{attach::{enchanted_creature_cant_attack, enchanted_creature_cant_block, exile_enchanted_creature}, targets, tokens};
use cantrip_oracle as oracle;

/// "Exile enchanted creature. Create a Blood token." (CR 701.13, 111.10g): the creature is exiled first, if it is still there, and the
/// Blood token is made either way, since the second sentence does not depend on the first.
fn exile_enchanted_creature_and_create_a_blood_token(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    exile_enchanted_creature(g, item)?;
    g.end_sentence();
    tokens::create_blood(g, item.controller)
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[ability(cost("{4}{W}"), exile_enchanted_creature_and_create_a_blood_token, "{4}{W}: Exile enchanted creature. Create a Blood token.")],
    attack_rules: &[enchanted_creature_cant_attack],
    block_rules: &[enchanted_creature_cant_block],
    ..oracle::SIGARDAS_IMPRISONMENT
};

pub static EXTRA: &[&CardDef] = &[&tokens::BLOOD];

use cantrip_api::*;
use cantrip_mechanics::amass::amass_zombies;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// "Enter the God-Eternals deals 4 damage to target creature and you gain life equal to the damage dealt this way. Target player
/// mills four cards. Amass Zombies 4." (CR 120.3e, 119.3, 701.47a): the life is the damage
/// really dealt, less what was prevented and not limited by the creature's toughness. Each target is judged on its own (CR 608.2b):
/// with one of them illegal the spell does the rest.
fn damage_mill_and_amass(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.target_legal(item, 0) {
        let dealt = g.damage(item.object, item.target(0), 4);
        g.gain_life(item.controller, dealt as i32);
    }
    if let Some(player) = targets::player(g, item, 1) {
        g.mill(player, 4);
    }
    amass_zombies::<4>(g, item)
}

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE_ARMY];

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE, targets::PLAYER], damage_mill_and_amass),
    ..oracle::ENTER_THE_GOD_ETERNALS
};

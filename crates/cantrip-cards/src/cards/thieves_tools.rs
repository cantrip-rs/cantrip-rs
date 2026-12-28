use cantrip_api::*;
use cantrip_mechanics::attach::equip;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Equipped creature can't be blocked as long as its power is 3 or less." (CR 509.1b): a block rule of the Equipment's, read for
/// the creature it is attached to. While that creature is attached and its power is 3 or less, no creature may block it; with more
/// power, or when unattached, it is blocked as usual.
fn equipped_cant_be_blocked_at_power_3_or_less(q: &dyn Query, source: ObjectId, _: ObjectId, attacker: ObjectId) -> bool {
    q.obj(source).attached_to != Some(attacker) || q.chars(attacker).power.unwrap_or(0) > 3
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, tokens::create_a_treasure, "When this Equipment enters, create a Treasure token."),
        equip(mana("{2}"), "Equip {2}"),
    ],
    block_rules: &[equipped_cant_be_blocked_at_power_3_or_less],
    ..oracle::THIEVES_TOOLS
};

/// The Treasure token the enters trigger makes.
pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];

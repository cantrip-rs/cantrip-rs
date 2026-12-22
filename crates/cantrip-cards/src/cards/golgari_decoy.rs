use cantrip_api::*;
use cantrip_mechanics::scavenge;
use cantrip_oracle as oracle;

/// "All creatures able to block this creature do so." (CR 509.1c): a requirement on every creature able to block this
/// creature when it attacks; a creature that can't block (CR 509.1b) is under no requirement, which the core judges. Here
/// the creature with the ability is the attacker, so the requirement applies only when the attacker is this card, unlike
/// Lure, whose requirement follows the creature it enchants.
fn able_blockers_block_it(_: &dyn Query, source: ObjectId, _: ObjectId, attacker: ObjectId) -> bool {
    attacker == source
}

pub static CARD: CardDef = CardDef {
    abilities: &[scavenge::ability(
        mana("{3}{G}{G}"),
        "Scavenge {3}{G}{G} ({3}{G}{G}, Exile this card from your graveyard: Put a number of +1/+1 counters equal to this card's power on target creature. Scavenge only as a sorcery.)",
    )],
    block_requirements: &[able_blockers_block_it],
    ..oracle::GOLGARI_DECOY
};

use cantrip_api::*;
use cantrip_mechanics::{attach, bestow, statics};
use cantrip_oracle as oracle;

/// "All creatures able to block this creature or enchanted creature do so." (CR 509.1c): a requirement on every creature the
/// restrictions let block the attacker it names. As a creature, this card is that attacker; as an Aura, the enchanted creature is.
/// Whether a creature is able to block is the core's to judge (CR 509.1b), as for Lure. The requirement gives no creature the
/// ability to block, and the defending player obeys as many such requirements as any legal declaration could.
fn able_blockers_block_this_or_enchanted(q: &dyn Query, source: ObjectId, _: ObjectId, attacker: ObjectId) -> bool {
    attacker == source || q.attached_to(source) == Some(attacker)
}

/// Bestow {5}{G} (CR 702.103): as an Aura, the enchanted creature gets +1/+1 (CR 613.4c). The blocking requirement is
/// one ability of the card, which names "this creature or enchanted creature" and so serves both forms.
pub static BESTOWED: CardDef = bestow::bestowed(oracle::NOBLE_QUARRY);

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        attach::attached_object,
        statics::plus_pt::<1, 1>,
        "Enchanted creature gets +1/+1.",
    )],
    block_requirements: &[able_blockers_block_this_or_enchanted],
    bestow: Some(&BESTOWED),
    bestow_cost: mana("{5}{G}"),
    ..oracle::NOBLE_QUARRY
};

pub static EXTRA: &[&CardDef] = &[&BESTOWED];

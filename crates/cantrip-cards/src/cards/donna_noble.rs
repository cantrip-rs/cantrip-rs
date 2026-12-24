use cantrip_api::*;
use cantrip_mechanics::{soulbond, targets};
use cantrip_oracle as oracle;

/// "Donna Noble or a creature it's paired with is dealt damage" (CR 120.3, 702.95b): each of the two is a recipient of its own,
/// so damage dealt to both at once is two events. The pair still stands as lethal damage is dealt.
fn this_or_its_partner(q: &dyn Query, me: &Asker, dealt: &history::DamageDealt) -> bool {
    dealt.target.object().is_some_and(|hurt| hurt == me.source || q.paired_with(me.source) == Some(hurt))
}

/// "Donna Noble deals that much damage to target opponent" (CR 120.3): Donna is the source, as she last existed if she has left
/// the battlefield (CR 113.7a); the amount is all the damage dealt to that creature at once.
fn that_much_to_target_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.damage(item.object, item.target(0), item.matched_damage_amount());
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        soulbond::WHEN_THIS_ENTERS,
        soulbond::WHENEVER_ANOTHER_ENTERS,
        triggered(
            when_dealt_damage(this_or_its_partner),
            that_much_to_target_opponent,
            "Whenever Donna Noble or a creature it's paired with is dealt damage, Donna Noble deals that much damage to target opponent.",
        )
        .damage_amount()
        .targets(&[targets::OPPONENT]),
    ],
    ..oracle::DONNA_NOBLE
};

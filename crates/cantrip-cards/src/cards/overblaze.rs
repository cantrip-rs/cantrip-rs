use cantrip_api::*;
use cantrip_mechanics::{replacements, targets};
use cantrip_oracle as oracle;

/// "Each time target permanent would deal damage to a permanent or player this turn" (CR 614.1a): any damage, combat or not,
/// whose source is the permanent the effect is on.
fn the_permanent_would_deal_damage(_: &dyn Query, _: &Asker, permanent: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if d.source == permanent)
}

/// "Each time target permanent would deal damage to a permanent or player this turn, it deals double that damage to that permanent
/// or player instead" (CR 614.1a, 611.2a): the target gets this card's granted replacement 0 until end of turn.
fn target_deals_double_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let doubled = EffectKind::Replacement { card: item.ability.card, index: 0, to: Target::None, into: Target::None, value: 0 };
    g.add_effect(item.object, permanent, doubled, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PERMANENT], target_deals_double_damage),
    splice: Some(Splice::onto_arcane(cost("{2}{R}{R}"))),
    granted_replacements: &[granted_replacement(
        ReplacementKind::Damage,
        the_permanent_would_deal_damage,
        |q, asker, _, proposal| replacements::double_that_damage(q, asker, proposal),
        "deals double that damage instead",
    )
    .text("Each time target permanent would deal damage to a permanent or player this turn, it deals double that damage to that permanent or player instead.")],
    ..oracle::OVERBLAZE
};

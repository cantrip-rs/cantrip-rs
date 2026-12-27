use cantrip_api::*;
use cantrip_mechanics::{artifacts_you_control, destroy_target, targets, tokens, you_control_an_enchantment};
use cantrip_oracle as oracle;

/// "Target artifact, enchantment, or tapped creature" (CR 115.1, 608.2b).
fn artifact_enchantment_or_tapped_creature(q: &dyn Query, _: &Asker, t: Target) -> bool {
    let Target::Object(id) = t else { return false };
    let chars = q.chars(id);
    targets::permanent(q, id)
        && (chars.is(CardType::Artifact) || chars.is(CardType::Enchantment) || (chars.is(CardType::Creature) && q.obj(id).tapped))
}

/// "Destroy up to one target artifact, enchantment, or tapped creature. Then if you control an artifact and an enchantment,
/// create a 2/2 white Samurai creature token with vigilance." (CR 608.2c, 111.1): asked after the destroying, so the target
/// that left counts for nothing; one permanent may be both.
fn destroy_then_samurai(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    destroy_target(g, item, 0);
    g.end_sentence();
    if artifacts_you_control(g, item.controller) >= 1 && you_control_an_enchantment(g, item.controller) {
        tokens::create(g, item.controller, &tokens::SAMURAI, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[up_to_one(artifact_enchantment_or_tapped_creature)], destroy_then_samurai),
    ..oracle::BANISHING_SLASH
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAMURAI];

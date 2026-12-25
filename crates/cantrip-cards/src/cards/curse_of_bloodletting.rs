use cantrip_api::*;
use cantrip_mechanics::{replacements, targets};
use cantrip_oracle as oracle;

/// "If a source would deal damage to enchanted player, it deals double that damage to that player instead." (CR 614.1a, 120.3):
/// any source's damage to the enchanted player, combat or not, doubled once it's dealt. Damage already prevented to nothing is
/// no damage (CR 615.6), and nothing is left to double.
fn damage_to_enchanted_player(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    let Some(enchanted) = q.state().obj(asker.source).attached_player else { return false };
    matches!(proposal, Proposal::Damage(d) if d.amount > 0 && d.target == Target::Player(enchanted))
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::PLAYER),
    replacements: &[replacement(
        ReplacementKind::Damage,
        damage_to_enchanted_player,
        replacements::double_that_damage,
        "deals double that damage to that player instead",
    )],
    ..oracle::CURSE_OF_BLOODLETTING
};

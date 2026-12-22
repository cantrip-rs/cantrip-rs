use cantrip_api::*;
use cantrip_mechanics::{effects, replacements::dealt_to_this_creature_instead, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "All damage that would be dealt to you" (CR 614.9): any source's, combat or not, whether or not its controller is the monarch.
fn damage_to_you(_: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if d.amount > 0 && d.target == Target::Player(asker.controller))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, effects::become_monarch, "When this creature enters, you become the monarch.")],
    replacements: &[replacement(
        ReplacementKind::Damage,
        damage_to_you,
        dealt_to_this_creature_instead,
        "All damage that would be dealt to you is dealt to this creature instead.",
    )],
    ..oracle::PROTECTOR_OF_THE_CROWN
};

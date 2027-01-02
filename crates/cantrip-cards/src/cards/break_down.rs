use cantrip_api::*;
use cantrip_mechanics::{destroy_target, targets, tokens};
use cantrip_oracle as oracle;

/// "Destroy target artifact or enchantment. Create a Junk token." (CR 608.2c, 701.8a): the instructions are carried out in the
/// order written, and the Junk is made whenever the spell resolves, even when the destruction does nothing. The spell has one
/// target, so it does not resolve at all if that target is gone (CR 608.2b).
fn destroy_and_make_a_junk(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    destroy_target(g, item, 0);
    g.end_sentence();
    tokens::create_a_junk_token(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::ARTIFACT_OR_ENCHANTMENT], destroy_and_make_a_junk), ..oracle::BREAK_DOWN };

pub static EXTRA: &[&CardDef] = &[&tokens::JUNK];

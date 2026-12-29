use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target artifact or enchantment. You may put a land card from your hand onto the battlefield." (CR 701.8a, 305.4): the
/// land is put there, not played; an indestructible target stays and the land may still be put, and a spell whose target has
/// become illegal does neither (CR 608.2b).
fn destroy_then_may_put_a_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_first_target(g, item)?;
    g.end_sentence();
    effects::may_put_a_land_from_hand(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::ARTIFACT_OR_ENCHANTMENT], destroy_then_may_put_a_land), ..oracle::BROKEN_BOND };

use cantrip_api::*;
use cantrip_mechanics::{destroy_target, effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target artifact."
fn destroy_artifact(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    destroy_target(g, item, 0);
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(destroy_artifact, "Destroy target artifact.").targets(&[targets::ARTIFACT]),
    mode(effects::damage_first_target::<4>, "Glorious Decay deals 4 damage to target creature with flying.").targets(&[targets::CREATURE_WITH_FLYING]),
    mode(effects::exile_first_target_then_draw_a_card, "Exile target card from a graveyard. Draw a card.").targets(&[targets::CARD_IN_A_GRAVEYARD]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::GLORIOUS_DECAY };

use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

fn target_player_draws_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_draws(g, item, 0, 1);
    Ok(())
}

/// Choose five; you may choose the same mode more than once (CR 700.2d), and the modes chosen are followed in the order printed
/// (CR 700.2, 608.2c).
static MODAL: ModalDef = modes(&[
    mode(effects::target_creature_phases_out, "Target permanent phases out.").targets(&[targets::PERMANENT]),
    mode(target_player_draws_a_card, "Target player draws a card.").targets(&[targets::PLAYER]),
    mode(effects::exile_first_target_players_graveyard, "Exile target player's graveyard.").targets(&[targets::PLAYER]),
    mode(effects::damage_first_target::<2>, "Unite the Coalition deals 2 damage to any target.").targets(&[targets::ANY]),
    mode(effects::destroy_first_target, "Destroy target artifact or enchantment.").targets(&[targets::ARTIFACT_OR_ENCHANTMENT]),
])
.choose(5, 5)
.repeat();

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::UNITE_THE_COALITION };

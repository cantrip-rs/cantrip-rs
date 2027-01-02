use cantrip_api::*;
use cantrip_mechanics::{effects, first_target_player_sacrifices_a_creature, targets};
use cantrip_oracle as oracle;

/// "If you control a creature with power 4 or greater, you gain 4 life." (CR 608.2c, 608.2e): read once the sacrifice is done, as the
/// creatures you control are then, with the powers the layers give them now (CR 613.4).
fn you_control_a_creature_with_power_4_or_greater(g: &mut dyn Game, controller: PlayerId) -> bool {
    let q: &dyn Query = g;
    q.permanents_of(controller).into_iter().any(|id| q.chars(id).is(CardType::Creature) && q.chars(id).power.is_some_and(|p| p >= 4))
}

/// "Target opponent sacrifices a creature of their choice. If you control a creature with power 4 or greater, you gain 4 life."
/// (CR 701.21a, 608.2c): the sacrifice is its own sentence, so the life is gained whether or not the opponent had a creature to
/// sacrifice, but only if the check finds a creature of yours with power 4 or greater.
fn sacrifice_then_gain_4_if_power_4(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    first_target_player_sacrifices_a_creature(g, item)?;
    g.end_sentence();
    if you_control_a_creature_with_power_4_or_greater(g, item.controller) {
        effects::gain_life(g, item, 4)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::OPPONENT], sacrifice_then_gain_4_if_power_4), ..oracle::UNDERCITYS_EMBRACE };

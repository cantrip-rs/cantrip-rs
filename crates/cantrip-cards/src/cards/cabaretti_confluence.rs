use cantrip_api::*;
use cantrip_mechanics::{copy, effects, pump, targets};
use cantrip_oracle as oracle;

fn creatures_target_player_controls_get(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let creatures: Vec<ObjectId> = g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    instruction(g, |g| {
        for &creature in &creatures {
            pump(g, item.object, creature, 1, 1);
            effects::gain_until_end_of_turn(g, item.object, creature, Keyword::FirstStrike);
        }
    });
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(
        copy::create_copy_of_target_with_haste_sacrificed_at_end_step,
        "Create a token that's a copy of target creature you control. It gains haste. Sacrifice it at the beginning of the next end step.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL]),
    mode(effects::exile_first_target, "Exile target artifact or enchantment.").targets(&[targets::ARTIFACT_OR_ENCHANTMENT]),
    mode(creatures_target_player_controls_get, "Creatures target player controls get +1/+1 and gain first strike until end of turn.")
        .targets(&[targets::PLAYER]),
])
.choose(3, 3)
.repeat();

/// "Choose three. You may choose the same mode more than once" (CR 700.2d): each choice of a mode has its own target. The token's haste is
/// no part of what it copies, and the delayed trigger sacrifices only the tokens that mode made (CR 603.7).
pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    delayed: &[copy::SACRIFICE_IT_AT_END_STEP],
    ..oracle::CABARETTI_CONFLUENCE
};

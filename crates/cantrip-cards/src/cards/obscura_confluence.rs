use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, targets};
use cantrip_oracle as oracle;

/// "Until end of turn, target creature loses all abilities and has base power and toughness 1/1" (CR 611.2a, 613.1f, 613.4b): one
/// instruction. Its counters and what else changes its power and toughness count on top (CR 613.4c), and an ability it gains later
/// is kept (CR 613.7).
fn loses_all_abilities_and_is_one_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    instruction(g, |g| {
        g.add_effect(item.object, creature, EffectKind::LoseAllAbilities, Duration::EndOfTurn);
        g.add_effect(item.object, creature, EffectKind::SetPt(1, 1), Duration::EndOfTurn);
    });
    Ok(())
}

/// "Target player returns a creature card from their graveyard to their hand": the card is no target. That player chooses it as
/// the mode resolves (CR 608.2d), so a creature card an earlier mode's connive discarded can be the one, and must take one if there
/// is any.
fn target_player_returns_a_creature_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let creatures: Vec<ObjectId> = g.state().graveyard_cards(player).filter(|&c| g.chars(c).is(CardType::Creature)).collect();
    let chosen = choose::select(g, player, item.object, Purpose::ReturnToHand, creatures, select::creature_cards(select::exactly(1)))?;
    g.return_to_hand(&chosen);
    Ok(())
}

/// Choose three; you may choose the same mode more than once (CR 700.2d).
static MODAL: ModalDef = modes(&[
    mode(loses_all_abilities_and_is_one_one, "Until end of turn, target creature loses all abilities and has base power and toughness 1/1.")
        .targets(&[targets::CREATURE]),
    mode(
        effects::target_connives,
        "Target creature connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on that creature.)",
    )
    .targets(&[targets::CREATURE]),
    mode(target_player_returns_a_creature_card, "Target player returns a creature card from their graveyard to their hand.").targets(&[targets::PLAYER]),
])
.choose(3, 3)
.repeat();

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::OBSCURA_CONFLUENCE };

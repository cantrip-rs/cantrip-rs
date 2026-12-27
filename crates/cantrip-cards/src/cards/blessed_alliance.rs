use cantrip_api::*;
use cantrip_mechanics::escalate;
use cantrip_mechanics::{effects, sacrifice_one_of, targets};
use cantrip_oracle as oracle;

/// "Target opponent sacrifices an attacking creature of their choice" (CR 701.21a, 608.2b): the creatures are those attacking as
/// this resolves, and the opponent chooses one of them when they control more than one; none if the opponent is no longer legal.
fn opponent_sacrifices_an_attacking_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let attackers: Vec<ObjectId> =
        g.permanents_of(opponent).into_iter().filter(|&id| g.chars(id).is(CardType::Creature) && g.is_attacking(id)).collect();
    sacrifice_one_of(g, opponent, item.object, 1, attackers)?;
    Ok(())
}

/// Escalate (CR 702.120): {2} for each mode chosen beyond the first.
const MODES: &[ModeDef] = &[
    mode(effects::target_player_gains::<4>, "Target player gains 4 life.").targets(&[targets::PLAYER]),
    mode(effects::untap_targets, "Untap up to two target creatures.").targets(&[targets::CREATURE.between(0, 2)]),
    mode(opponent_sacrifices_an_attacking_creature, "Target opponent sacrifices an attacking creature of their choice.")
        .targets(&[targets::OPPONENT]),
];

static MODAL: ModalDef = escalate::modal(MODES, Cost::mana(mana("{2}")));

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::BLESSED_ALLIANCE };

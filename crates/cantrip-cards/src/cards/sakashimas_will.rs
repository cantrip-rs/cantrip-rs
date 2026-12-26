use cantrip_api::*;
use cantrip_mechanics::{choose, commander, copy, select, targets};
use cantrip_oracle as oracle;

fn creatures_of(g: &dyn Game, player: PlayerId) -> Vec<ObjectId> {
    g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect()
}

const A_CREATURE: Selection = select::creature_permanents(select::exactly(1));

/// "Target opponent chooses a creature they control. You gain control of it" (CR 608.2d, 110.2): for good (CR 611.2a).
fn take_the_creature_target_opponent_chooses(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let creatures = creatures_of(g, opponent);
    let Some(&chosen) = choose::select(g, opponent, item.object, Purpose::Optional, creatures, A_CREATURE)?.first() else { return Ok(()) };
    g.add_effect(item.object, chosen, EffectKind::Control(item.controller), Duration::Indefinite);
    Ok(())
}

/// "Choose a creature you control. Each other creature you control becomes a copy of that creature until end of turn" (CR 608.2d,
/// 707.2, 611.2c): chosen as this mode resolves, so the creature just gained is one of them.
fn choose_what_your_creatures_become(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let creatures = creatures_of(g, you);
    let Some(&original) = choose::select(g, you, item.object, Purpose::CopyWhich, creatures, A_CREATURE)?.first() else { return Ok(()) };
    copy::each_other_becomes_a_copy(g, item, original, CardType::Creature, Some(you), |copied| copied);
    Ok(())
}

/// "Choose one. If you control a commander as you cast this spell, you may choose both instead" (CR 601.2b, 700.2), in printed order
/// (CR 608.2c).
static MODAL: ModalDef = modes(&[
    mode(take_the_creature_target_opponent_chooses, "Target opponent chooses a creature they control. You gain control of it.").targets(&[targets::OPPONENT]),
    mode(choose_what_your_creatures_become, "Choose a creature you control. Each other creature you control becomes a copy of that creature until end of turn."),
])
.up_to_if(commander::you_control_a_commander, 2);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::SAKASHIMAS_WILL };

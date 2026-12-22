use cantrip_api::*;
use cantrip_mechanics::{delayed, tokens};
use cantrip_oracle as oracle;

/// This spell costs {1} less to cast for each attacking creature (CR 601.2f, 506.4): the attackers of every player, generic mana
/// only, and nothing outside combat. A creature that has died or left combat is no longer among `attackers` (CR 506.4).
fn cheaper_per_attacker(q: &dyn Query, _: ObjectId, _: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::less(q.state().attackers.len() as u32)
}

/// The 6/12 colorless Construct artifact creature token with trample that Stone Idol Trap makes.
pub static CONSTRUCT_6_12_TRAMPLE: CardDef = CardDef {
    colors: Some(ColorSet::NONE),
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    power: Some(6),
    toughness: Some(12),
    keywords: Keywords::of(&[Keyword::Trample]),
    text: "Trample",
    ..token!(Construct)
};

/// "Create a 6/12 colorless Construct artifact creature token with trample" (CR 111.1), then a delayed ability about exactly that
/// token (CR 603.7c) exiles it at the beginning of your next end step: made during your own end step, the one of your next turn.
fn create_construct(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let made = tokens::create(g, item.controller, &CONSTRUCT_6_12_TRAMPLE, 1)?;
    delayed::at_your_next_end_step_about(g, item, 0, &made);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], create_construct),
    own_cost_changes: &[cheaper_per_attacker],
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile it at the beginning of your next end step.")],
    ..oracle::STONE_IDOL_TRAP
};

pub static EXTRA: &[&CardDef] = &[&CONSTRUCT_6_12_TRAMPLE];

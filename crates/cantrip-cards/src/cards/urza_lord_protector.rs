use cantrip_api::*;
use cantrip_mechanics::{effects, meld, targets, tokens};
use cantrip_oracle as oracle;

const STONES: &str = "The Mightstone and Weakstone";

/// "Artifact, instant, and sorcery spells" (CR 601.2f): one that is two of them is reduced once.
fn artifact_instant_or_sorcery(q: &dyn Query, costed: Costed) -> bool {
    let Costed::Spell(spell) = costed else { return false };
    [CardType::Artifact, CardType::Instant, CardType::Sorcery].iter().any(|&kind| q.chars(spell).is(kind))
}

/// "Artifact, instant, and sorcery spells you cast cost {1} less to cast." (CR 601.2f, 118.7a)
fn yours_cost_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    if player == q.controller(source) && artifact_instant_or_sorcery(q, costed) { CostDelta::less(1) } else { CostDelta::NONE }
}

/// "If you both own and control Urza, Lord Protector and an artifact named The Mightstone and Weakstone, exile them, then meld
/// them into Urza, Planeswalker." (CR 701.42a, 713.1a, 608.2c): asked only as the ability resolves.
fn meld_with_the_stones(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    meld::if_both_exile_then_meld(g, item, CardType::Artifact, STONES)
}

/// "The loyalty abilities of Urza" (CR 201.5): his own, no other planeswalker's.
fn his_own(_: &dyn Query, asker: &Asker, permanent: ObjectId) -> bool {
    permanent == asker.source
}

fn less_this_turn(q: &dyn Query, _: ObjectId, _: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    if artifact_instant_or_sorcery(q, costed) { CostDelta::less(2) } else { CostDelta::NONE }
}

/// "+2: Artifact, instant, and sorcery spells you cast this turn cost {2} less to cast. You gain 2 life." (CR 611.2c, 601.2f): the
/// effect is on the player and lasts the turn whether or not Urza stays; two of them are {4} less.
fn cheaper_spells_and_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.spells_cost_this_turn(item, item.controller, 0);
    effects::gain_life(g, item, 2)
}

/// "0: Create two 1/1 colorless Soldier artifact creature tokens." (CR 111.1)
fn two_soldiers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SOLDIER_ARTIFACT, 2)?;
    Ok(())
}

/// "−10: Artifacts and planeswalkers you control gain indestructible until end of turn. Destroy all nonland permanents."
/// (CR 608.2c, 702.12b, 701.8a): in that order, so what has just gained indestructible is not destroyed; the rest of the nonland
/// permanents, whoever controls them, are destroyed at once.
fn protect_then_destroy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::permanents_you_control_where_gain(g, item, &[Keyword::Indestructible], |g, id| {
        g.chars(id).is(CardType::Artifact) || g.chars(id).is(CardType::Planeswalker)
    });
    g.end_sentence();
    let doomed: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| !g.chars(id).is(CardType::Land)).collect();
    g.destroy_all(&doomed);
    Ok(())
}

/// The meld card of Urza, Lord Protector and The Mightstone and Weakstone (CR 713.1a): a combined back face, which has no
/// characteristics outside the melded permanent (CR 713.1b).
pub static PLANESWALKER: CardDef = CardDef {
    // "You may activate the loyalty abilities of Urza twice each turn rather than only once." (CR 606.3)
    activation_allowances: &[ActivationAllowance { abilities: LimitedAbilities::Loyalty, times: ActivationTimes::RatherThanOnce(2), applies: his_own }],
    abilities: &[
        ability(loyalty(2), cheaper_spells_and_life, "+2: Artifact, instant, and sorcery spells you cast this turn cost {2} less to cast. You gain 2 life."),
        ability(loyalty(1), effects::draw_then_discard::<2, 1>, "+1: Draw two cards, then discard a card."),
        ability(loyalty(0), two_soldiers, "0: Create two 1/1 colorless Soldier artifact creature tokens."),
        ability(loyalty(-3), effects::exile_first_target, "\u{2212}3: Exile target nonland permanent.").targets(&[targets::NONLAND_PERMANENT]),
        ability(loyalty(-10), protect_then_destroy, "\u{2212}10: Artifacts and planeswalkers you control gain indestructible until end of turn. Destroy all nonland permanents."),
    ],
    lasting_cost_changes: &[LastingCostChange { text: "Artifact, instant, and sorcery spells you cast this turn cost {2} less to cast.", change: less_this_turn, next: None }],
    ..oracle::URZA_PLANESWALKER
};

pub static CARD: CardDef = CardDef {
    cost_changes: &[yours_cost_less],
    abilities: &[ability(
        cost("{7}"),
        meld_with_the_stones,
        "{7}: If you both own and control Urza, Lord Protector and an artifact named The Mightstone and Weakstone, exile them, then meld them into Urza, Planeswalker. Activate only as a sorcery.",
    )
    .sorcery_speed()],
    meld: Some(Meld { with: STONES, into: &PLANESWALKER }),
    ..oracle::URZA_LORD_PROTECTOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER_ARTIFACT];

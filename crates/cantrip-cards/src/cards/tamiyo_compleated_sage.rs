use cantrip_api::*;
use cantrip_mechanics::{compleated::COMPLEATED, cost_reduction, effects, targets, tokens};
use cantrip_oracle as oracle;

/// "+1: Tap up to one target artifact or creature. It doesn't untap during its controller's next untap step." (CR 701.26a,
/// 502.3, 611.2a): two sentences, so two instructions (CR 608.2c). "Its controller" is whoever controls it as that untap step
/// comes, and the effect holds a permanent already tapped as much as one this taps. None chosen, nothing happens but the cost.
fn tap_and_keep_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    g.tap(permanent);
    g.end_sentence();
    g.add_effect(item.object, permanent, EffectKind::DoesntUntap, Duration::DuringItsControllersNextUntapStep);
    Ok(())
}

/// "Target nonland permanent card with mana value X from your graveyard" (CR 115.1, 110.4a, 202.3, 107.3a): X is the one
/// announced for the loyalty cost, before the target is chosen (CR 601.2b-c by way of 602.2b), and the card is judged again
/// as the ability resolves (CR 608.2b).
fn nonland_permanent_card_with_mana_value_x_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::nonland_permanent_card_in_your_graveyard(q, asker, t) && targets::mana_value_is_x(q, id))
}

/// "−X: Exile target nonland permanent card with mana value X from your graveyard. Create a token that's a copy of that
/// card." (CR 707.2, 111.1): the token has the copiable values of the card as it is in exile - its printed characteristics -
/// under the ability's controller. With the target gone, nothing happens (CR 608.2b).
fn exile_and_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let exiled = g.exile(card);
    let values = g.copiable_values(exiled);
    g.create_token_copies_of(values, item.controller, 1)?;
    Ok(())
}

/// Tamiyo's Notebook, "a legendary colorless Book artifact token with 'Spells you cast cost {2} less to cast' and '{T}: Draw
/// a card.'" (CR 111.4: named by the text that makes it; 205.4a, 601.2f).
pub static TAMIYOS_NOTEBOOK: CardDef = CardDef {
    name: "Tamiyo's Notebook",
    has_cost: false,
    types: TypeSet::of(&[CardType::Artifact]),
    supertypes: Supertypes { basic: false, legendary: true, snow: false, world: false },
    subtypes: SubtypeSet::of(&[Subtype::Book]),
    abilities: &[ability(TAP, |g, item| effects::draw(g, item, 1), "{T}: Draw a card.")],
    cost_changes: &[cost_reduction::spells_you_cast_cost_less::<2>],
    text: "Spells you cast cost {2} less to cast.\n{T}: Draw a card.",
    ..CardDef::BLANK
};

/// "−7: Create Tamiyo's Notebook ..." (CR 111.1): one `TAMIYOS_NOTEBOOK` under the ability's controller.
fn create_notebook(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &TAMIYOS_NOTEBOOK, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            tap_and_keep_tapped,
            "+1: Tap up to one target artifact or creature. It doesn't untap during its controller's next untap step.",
        )
        .targets(&[up_to_one(targets::artifact_or_creature_filter)]),
        ability(
            loyalty_minus_x(),
            exile_and_copy,
            "\u{2212}X: Exile target nonland permanent card with mana value X from your graveyard. Create a token that's a copy of that card.",
        )
        .targets(&[target(nonland_permanent_card_with_mana_value_x_in_your_graveyard)])
        .targets_after_x(),
        ability(
            loyalty(-7),
            create_notebook,
            "\u{2212}7: Create Tamiyo's Notebook, a legendary colorless Book artifact token with \"Spells you cast cost {2} less to cast\" and \"{T}: Draw a card.\"",
        ),
    ],
    replacements: &[COMPLEATED],
    ..oracle::TAMIYO_COMPLEATED_SAGE
};

pub static EXTRA: &[&CardDef] = &[&TAMIYOS_NOTEBOOK];

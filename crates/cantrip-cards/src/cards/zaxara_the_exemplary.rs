use cantrip_api::*;
use cantrip_mechanics::{effects, mana, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// The 0/0 green Hydra creature token (CR 111.4).
static HYDRA: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(0),
    ..token!(Hydra)
};

/// "Create a 0/0 green Hydra creature token, then put X +1/+1 counters on it." (CR 111.1, 107.3a, 608.2h): X is that of the
/// spell that was cast, read on the stack or as it last was there; with X of 0 the token dies to state-based actions. A
/// token doubler makes several, each of which gets X counters (its rulings).
fn hydra_with_x_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    let x = targets::spell_or_last_known(g, spell).map_or(0, |i| i.x) as i32;
    let hydras = tokens::create(g, item.controller, &HYDRA, 1)?;
    g.end_sentence();
    effects::counters_on_each(g, &hydras, CounterKind::PlusOne, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana::TAP_ADD_TWO_ANY_ONE_COLOR,
        triggered(
            triggers::YOU_CAST_A_SPELL_WITH_X_IN_ITS_MANA_COST,
            hydra_with_x_counters,
            "Whenever you cast a spell with {X} in its mana cost, create a 0/0 green Hydra creature token, then put X +1/+1 counters on it.",
        ),
    ],
    ..oracle::ZAXARA_THE_EXEMPLARY
};

pub static EXTRA: &[&CardDef] = &[&HYDRA];

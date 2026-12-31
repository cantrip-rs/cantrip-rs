use cantrip_api::*;
use cantrip_mechanics::{effects, sacrifice_chosen, tokens, triggers};
use cantrip_oracle as oracle;

/// "Add {R} or {G}. You gain 2 life." A mana ability (CR 605.1a): the life is gained as it resolves.
fn add_chosen_and_gain_two(g: &mut dyn Game, asker: &Asker, color: Option<Color>) -> Result<(), Suspend> {
    if let Some(c) = color {
        g.add_mana(asker.controller, c.mana(), 1);
    }
    g.gain_life(asker.controller, 2);
    Ok(())
}

/// The colorless artifact token named Banana (CR 111.3, 111.4): the effect names it and gives it no subtype.
pub static BANANA: CardDef = CardDef {
    name: "Banana",
    has_cost: false,
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[mana_ability(
        TAP.and(SACRIFICE_THIS),
        add_one_of(&[Color::Red, Color::Green]).by(add_chosen_and_gain_two),
        "{T}, Sacrifice this token: Add {R} or {G}. You gain 2 life.",
    )],
    text: "{T}, Sacrifice this token: Add {R} or {G}. You gain 2 life.",
    ..CardDef::BLANK
};

fn each_player_creates_a_banana(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    tokens::each_player_creates(g, &BANANA, 1)?;
    Ok(())
}

/// "Put a +1/+1 counter on each creature you control that's an Ape or a Monkey" (CR 608.2c): as the ability resolves, the words read
/// through the text (CR 612.2), all at once.
fn a_counter_on_each_ape_and_monkey(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let words = g.words(item.object);
    let (ape, monkey) = (words.subtype(Subtype::Ape), words.subtype(Subtype::Monkey));
    let apes: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| {
            let chars = g.chars(id);
            chars.is(CardType::Creature) && (chars.has_subtype(ape) || chars.has_subtype(monkey))
        })
        .collect();
    effects::counters_on_each(g, &apes, CounterKind::PlusOne, 1);
    Ok(())
}

/// "Defending player sacrifices an artifact of their choice" (CR 508.5, 701.21a).
fn defending_player_sacrifices_an_artifact(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(defending) = g.defending_player(item.object) else { return Ok(()) };
    sacrifice_chosen(g, defending, item.object, 1, |c| c.is(CardType::Artifact)).map(drop)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, each_player_creates_a_banana, "{T}: Each player creates a colorless artifact token named Banana with \"{T}, Sacrifice this token: Add {R} or {G}. You gain 2 life.\""),
        triggered(
            triggers::AN_ARTIFACT_AN_OPPONENT_CONTROLS_IS_PUT_INTO_A_GRAVEYARD,
            a_counter_on_each_ape_and_monkey,
            "Whenever an artifact an opponent controls is put into a graveyard from the battlefield, put a +1/+1 counter on each creature you control that's an Ape or a Monkey.",
        ),
        triggered(triggers::THIS_ATTACKS, defending_player_sacrifices_an_artifact, "Whenever Kibo attacks, defending player sacrifices an artifact of their choice."),
    ],
    ..oracle::KIBO_UKTABI_PRINCE
};

pub static EXTRA: &[&CardDef] = &[&BANANA];

use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Ulasht enters with a +1/+1 counter on it for each other red creature you control and a +1/+1 counter on it for each other green
/// creature you control" (CR 614.1c, 122.1): counted as it enters, Ulasht itself left out. A creature that is both red and green
/// counts for each (the ruling of 2006-02-01); the creatures are the controller's as it enters, the colors as they are then (CR 608.2h).
fn enters_with_a_counter_per_other_red_and_green_creature(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let words = g.words(entering.object);
    let (red, green) = (words.color(Color::Red), words.color(Color::Green));
    let mut counters = 0;
    for id in g.permanents_of(entering.controller) {
        if id != entering.object && g.chars(id).is(CardType::Creature) {
            if g.chars(id).colors.has(red) {
                counters += 1;
            }
            if g.chars(id).colors.has(green) {
                counters += 1;
            }
        }
    }
    entering.counters[CounterKind::PlusOne as usize] += counters;
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(effects::damage_first_target::<1>, "Ulasht deals 1 damage to target creature.").targets(&[targets::CREATURE]),
    mode(tokens::create_a_saproling, "Create a 1/1 green Saproling creature token."),
]);

pub static CARD: CardDef = CardDef {
    enters: Some(enters_with_a_counter_per_other_red_and_green_creature),
    abilities: &[modal_ability(
        cost("{1}").and(remove_counters(CounterKind::PlusOne, 1)),
        &MODAL,
        "{1}, Remove a +1/+1 counter from Ulasht: Choose one \u{2014}\n\u{2022} Ulasht deals 1 damage to target creature.\n\u{2022} Create a 1/1 green Saproling creature token.",
    )],
    ..oracle::ULASHT_THE_HATE_SEED
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];

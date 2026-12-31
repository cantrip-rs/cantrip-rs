use cantrip_api::*;
use cantrip_mechanics::triggers::YOUR_END_STEP;
use cantrip_mechanics::{attach, counters, effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Target creature with a counter on it" (CR 115.1, 122.1): a creature on the battlefield, whoever controls it, that has a counter of
/// any kind now (CR 608.2b).
fn creature_with_a_counter(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t) && matches!(t, Target::Object(id) if q.obj(id).has_counters())
}

/// "If you control an enchanted creature" (CR 303.4b, 603.4): a creature with an Aura attached to it, whoever controls the Aura. Judged
/// as the ability resolves (CR 608.2c).
fn you_control_an_enchanted_creature(q: &dyn Query, controller: PlayerId) -> bool {
    q.permanents_of(controller).into_iter().any(|id| q.chars(id).is(CardType::Creature) && targets::is_enchanted(q, id))
}

/// "If you control an equipped creature": a creature you control with an Equipment attached to it, judged as the ability resolves
/// (CR 608.2c).
fn you_control_an_equipped_creature(q: &dyn Query, controller: PlayerId) -> bool {
    q.permanents_of(controller).into_iter().any(|id| q.chars(id).is(CardType::Creature) && attach::is_equipped(q, id))
}

/// Mode 2: "Draw a card if you control an enchanted creature" (CR 121.1, 608.2c): a mode chosen with no enchanted creature does nothing.
fn draw_if_you_control_an_enchanted_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if you_control_an_enchanted_creature(&*g, item.controller) {
        effects::draw(g, item, 1)?;
    }
    Ok(())
}

/// Mode 3: "Create a 1/1 colorless Spirit creature token if you control an equipped creature" (CR 111.1, 608.2c): with no equipped creature
/// the mode does nothing.
fn create_a_spirit_if_you_control_an_equipped_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if you_control_an_equipped_creature(&*g, item.controller) {
        tokens::create_a_colorless_spirit(g, item)?;
    }
    Ok(())
}

/// "Choose one or more" (CR 700.2, 700.2b): the chosen modes are carried out in the order written (CR 608.2c). Only the first has a
/// target (CR 700.2c).
static MODAL: ModalDef = modes(&[
    mode(counters::one_on_each_target::<{ CounterKind::PlusOne as usize }>, "Put a +1/+1 counter on target creature with a counter on it.")
        .targets(&[target(creature_with_a_counter)]),
    mode(draw_if_you_control_an_enchanted_creature, "Draw a card if you control an enchanted creature."),
    mode(create_a_spirit_if_you_control_an_equipped_creature, "Create a 1/1 colorless Spirit creature token if you control an equipped creature."),
])
.choose(1, 3);

pub static EXTRA: &[&CardDef] = &[&tokens::SPIRIT_1_1_COLORLESS];

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        YOUR_END_STEP,
        &MODAL,
        "At the beginning of your end step, choose one or more \u{2014} Put a +1/+1 counter on target creature with a counter on it; draw a card if you control an enchanted creature; or create a 1/1 colorless Spirit creature token if you control an equipped creature.",
    )],
    ..oracle::CONCORD_WITH_THE_KAMI
};

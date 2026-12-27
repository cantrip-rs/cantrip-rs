use cantrip_api::*;
use cantrip_mechanics::{
    each_discards_cards, each_opponent_sacrifices, effects, exile_this_then_return_it_front_face_up,
    exile_this_then_return_it_transformed_under_its_owners_control, graveyards, targets, triggers,
};
use cantrip_oracle as oracle;

fn nontoken_creature_or_planeswalker(q: &dyn Query, id: ObjectId) -> bool {
    let c = q.chars(id);
    !q.obj(id).token && (c.is(CardType::Creature) || c.is(CardType::Planeswalker))
}

fn each_opponent_sacrifices_a_nontoken_creature_or_planeswalker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    each_opponent_sacrifices(g, item.controller, item.object, 1, nontoken_creature_or_planeswalker)
}

/// "Only if an opponent has eight or more cards in their graveyard" (CR 602.5b): any one of them, not all together, asked as the ability
/// is activated and not again.
fn an_opponent_has_eight_cards_in_their_graveyard(q: &dyn Query, asker: &Asker) -> bool {
    q.state().opponents(asker.controller).any(|p| q.state().graveyard_cards(p).count() >= 8)
}

/// The slot for one opponent of "for each opponent, ... up to one target creature or planeswalker that player controls" (CR 601.2c, 115.1).
fn creature_or_planeswalker_the_slots_opponent_controls(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::controlled_by_slot_opponent(q, id) && {
        let c = q.chars(id);
        c.is(CardType::Creature) || c.is(CardType::Planeswalker)
    })
}

const FOR_EACH_OPPONENT: TargetSpec = target(creature_or_planeswalker_the_slots_opponent_controls)
    .between(0, TargetSpec::EACH_OPPONENT)
    .labelled("Creature or planeswalker {player} controls");

/// "Each opponent discards three cards, then mills three cards." (CR 101.4, 701.9a, 701.17a): the opponents choose in turn order and
/// discard together, then mill together.
fn each_opponent_discards_three_then_mills_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| p != item.controller).collect();
    each_discards_cards(g, &opponents, item.object, 3)?;
    effects::each_opponent_mills::<3>(g, item)
}

fn take_every_creature_card_then_return(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    graveyards::put_all_creature_cards_from_all_graveyards_onto_the_battlefield(g, item)?;
    exile_this_then_return_it_front_face_up(g, item)
}

pub static BACK: CardDef = CardDef {
    abilities: &[
        chapter(1, effects::destroy_each_target, "I \u{2014} For each opponent, destroy up to one target creature or planeswalker that player controls.")
            .targets(&[FOR_EACH_OPPONENT]),
        chapter(2, each_opponent_discards_three_then_mills_three, "II \u{2014} Each opponent discards three cards, then mills three cards."),
        chapter(
            3,
            take_every_creature_card_then_return,
            "III \u{2014} Put all creature cards from all graveyards onto the battlefield under your control. Exile this Saga, then return it to the battlefield (front face up).",
        ),
    ],
    ..oracle::THE_TRUE_SCRIPTURES
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            each_opponent_sacrifices_a_nontoken_creature_or_planeswalker,
            "When Sheoldred enters, each opponent sacrifices a nontoken creature or planeswalker of their choice.",
        ),
        ability(
            cost("{4}{B}"),
            exile_this_then_return_it_transformed_under_its_owners_control,
            "{4}{B}: Exile Sheoldred, then return it to the battlefield transformed under its owner's control. Activate only as a sorcery and only if an opponent has eight or more cards in their graveyard.",
        )
        .condition(an_opponent_has_eight_cards_in_their_graveyard)
        .sorcery_speed(),
    ],
    back: Some(&BACK),
    ..oracle::SHEOLDRED
};

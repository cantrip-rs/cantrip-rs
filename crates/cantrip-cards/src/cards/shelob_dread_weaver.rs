use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Put a creature card exiled with Shelob into its owner's graveyard" as a cost (CR 118.3, 406.6, 607.2a).
static PUT_AN_EXILED_CREATURE_CARD_INTO_THE_GRAVEYARD: pay::PayRule = pay::PayRule {
    does: pay::Does::new(pay::Act::Remove, pay::Zones::EXILE, pay::Zones::GRAVEYARD),
    takes: |q, p| {
        let exiled = q.exiled_with(q.linked_to(&p.asker)).into_iter().filter(|&card| q.chars(card).is(CardType::Creature)).collect();
        pay::Take { from: p.others(exiled), rule: p.exactly(1), slots: Vec::new() }
    },
    pay: |g, _, chosen| {
        g.put_into_graveyard(chosen);
        Ok(Some(chosen.to_vec()))
    },
    words: |_, _| "Put a creature card exiled with Shelob into its owner's graveyard".into(),
    ..pay::PayRule::NOTHING
};

/// "Put two +1/+1 counters on Shelob. Draw a card." (CR 122.1, 121.1.)
fn two_counters_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::PlusOne, 2);
    effects::draw(g, item, 1)
}

/// "Target creature card with mana value X exiled with Shelob" (CR 607.2a, 107.3a, 202.3): the X announced for this
/// activation, judged again on resolution (CR 608.2b).
fn creature_card_with_mana_value_x_exiled_with_shelob(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id)
        if q.chars(id).is(CardType::Creature) && q.exiled_with(q.linked_to(asker)).contains(&id) && targets::mana_value_is_x(q, id))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::nontoken_creature_an_opponent_controls_dies),
            effects::exile_what_it_became_with_this,
            "Whenever a nontoken creature an opponent controls dies, exile it.",
        ),
        ability(
            cost("{2}{B}").and(part(&PUT_AN_EXILED_CREATURE_CARD_INTO_THE_GRAVEYARD, 1)),
            two_counters_and_draw,
            "{2}{B}, Put a creature card exiled with Shelob into its owner's graveyard: Put two +1/+1 counters on Shelob. Draw a card.",
        ),
        ability(
            cost("{X}{1}{B}"),
            effects::return_first_target_to_battlefield_tapped,
            "{X}{1}{B}: Put target creature card with mana value X exiled with Shelob onto the battlefield tapped under your control.",
        )
        .targets(&[target(creature_card_with_mana_value_x_exiled_with_shelob)])
        .targets_after_x(),
    ],
    ..oracle::SHELOB_DREAD_WEAVER
};

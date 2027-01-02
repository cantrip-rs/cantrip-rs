use cantrip_api::*;
use cantrip_mechanics::{choose, double, lands_you_control, next_creature_counter::replace_how_the_spell_enters, select, targets};
use cantrip_oracle as oracle;

/// "You may put a creature card from your hand onto the battlefield. If its mana cost contains {X}, it enters with a number of
/// +1/+1 counters on it equal to the number of lands you control." (CR 608.2d, 614.1c, 614.12): a card that can't enter the
/// battlefield can't be chosen, and the counters are a replacement effect about the one that is (the card's granted
/// replacement 0), judged on it as it enters - with the mana cost a copy effect it enters with gives it (the ruling). "It" is
/// the creature this resolution puts there, so the effect carries this ability's serial as its value: a card that stays in the
/// hand after all (a Clone entering as a copy of a land under Worms of the Earth) has nothing of it if put there again this turn.
fn put_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let hand = g.state().zone(Zone::hand(you)).to_vec();
    // Asked whenever the hand has a card, so that asking tells nobody what it holds (CR 400.2).
    let mut able = Vec::new();
    for &card in &hand {
        if g.chars(card).is(CardType::Creature) && g.could_enter(card, you) {
            able.push(card);
        }
    }
    let rule = Selection::listed(select::up_to(1), &hand, able).called("creature");
    let chosen = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, hand, rule)?;
    let Some(&card) = chosen.first() else { return Ok(()) };
    replace_how_the_spell_enters(g, item, card, item.serial);
    g.put_onto_battlefield(card, you, false)?;
    Ok(())
}

/// The card it is about, put onto the battlefield from the hand by the ability that made this (its serial is this effect's value)
/// with {X} in its mana cost (CR 107.3, 614.12).
fn it_enters_with_x_in_its_cost(q: &dyn Query, _: &Asker, affected: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z) if z.object == affected && z.from.is(ZoneKind::Hand) && z.to.is(ZoneKind::Battlefield))
        && resolving_item(q.state()).is_some_and(|putting| putting.serial == q.replacement_value())
        && q.mana_cost(affected).x > 0
}

/// As many +1/+1 counters as its controller has lands as it enters (CR 608.2h, 122.6).
fn a_counter_per_land(q: &dyn Query, asker: &Asker, _: ObjectId, proposal: &mut Proposal) {
    let Proposal::ZoneChange(z) = proposal else { return };
    z.counters[CounterKind::PlusOne as usize] += lands_you_control(q, asker.controller) as i32;
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(
            1,
            put_a_creature,
            "I \u{2014} You may put a creature card from your hand onto the battlefield. If its mana cost contains {X}, it enters with a number of +1/+1 counters on it equal to the number of lands you control.",
        ),
        chapter(
            2,
            double::each_kind_of_counter_on_each_target,
            "II, III \u{2014} Double the number of each kind of counter on target creature you control.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
        chapter(
            3,
            double::each_kind_of_counter_on_each_target,
            "II, III \u{2014} Double the number of each kind of counter on target creature you control.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    granted_replacements: &[granted_replacement(
        ReplacementKind::ZoneChange,
        it_enters_with_x_in_its_cost,
        a_counter_per_land,
        "enters with a +1/+1 counter for each land you control",
    )
    .text("it enters with a number of +1/+1 counters on it equal to the number of lands you control.")],
    ..oracle::THE_FIRST_TYRANNIC_WAR
};

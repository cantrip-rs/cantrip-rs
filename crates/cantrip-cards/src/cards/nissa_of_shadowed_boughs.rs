use cantrip_api::*;
use cantrip_mechanics::{Animation, animate, choose, effects, lands_you_control, select, targets, triggers};
use cantrip_oracle as oracle;

const ANIMATE_IT: Question = Question::new(
    "AnimateLand",
    "have the land become a 3/3 Elemental creature with haste and menace until end of turn?",
    "It's still a land",
    "Animate it",
    "Leave it a land",
);

/// "+1: Untap target land you control. You may have it become a 3/3 Elemental creature with haste and menace until end of turn. It's
/// still a land." (CR 701.26b, 613.1d, 613.1f, 613.4b): one that is untapped already may be chosen (the ruling).
fn plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = targets::object(g, item, 0) else { return Ok(()) };
    g.untap(land);
    g.end_sentence();
    if !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ANIMATE_IT))? {
        return Ok(());
    }
    let animation = Animation {
        power: 3,
        toughness: 3,
        colors: None,
        types: TypeSet::NONE,
        subtypes: &[g.words(item.object).subtype(Subtype::Elemental)],
        all_creature_types: false,
        replaces_creature_types: false,
        keywords: Keywords::of(&[Keyword::Haste, Keyword::Menace]),
        ability: None,
    };
    animate(g, item.object, land, &animation, Duration::EndOfTurn);
    Ok(())
}

/// "−5: You may put a creature card with mana value less than or equal to the number of lands you control onto the battlefield from
/// your hand or graveyard with two +1/+1 counters on it." (CR 608.2h, 614.1c): the lands are counted as it resolves, and an {X} in the
/// card's cost is 0 (the ruling, CR 202.3e).
fn minus_five(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let lands = lands_you_control(g, you) as u32;
    let mut cards = g.state().zone(Zone::hand(you)).to_vec();
    cards.extend(g.state().graveyard_cards(you));
    let rule = select::creature_cards(select::up_to(1)).with(select::mana_value_at_most(lands));
    if let Some(&card) = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, cards, rule)?.first() {
        g.put_onto_battlefield_with_counters(card, you, false, &[(CounterKind::PlusOne, 2)])?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::LANDFALL, effects::put_loyalty_counter_on_this, "Landfall \u{2014} Whenever a land you control enters, put a loyalty counter on Nissa."),
        ability(
            loyalty(1),
            plus_one,
            "+1: Untap target land you control. You may have it become a 3/3 Elemental creature with haste and menace until end of turn. It's still a land.",
        )
        .targets(&[targets::LAND_YOU_CONTROL]),
        ability(
            loyalty(-5),
            minus_five,
            "\u{2212}5: You may put a creature card with mana value less than or equal to the number of lands you control onto the battlefield from your hand or graveyard with two +1/+1 counters on it.",
        ),
    ],
    ..oracle::NISSA_OF_SHADOWED_BOUGHS
};

use cantrip_api::*;
use cantrip_mechanics::{Animation, animate, effects, lands, meld, targets, triggers};
use cantrip_oracle as oracle;

const ARGOTH: &str = "Argoth, Sanctum of Nature";

/// "If there are four or more land cards in your graveyard and you both own and control Titania, Voice of Gaea and a land named
/// Argoth, Sanctum of Nature" (CR 603.4): asked as the ability triggers and again as it resolves.
fn four_lands_and_both(q: &dyn Query, asker: &Asker) -> bool {
    q.state().graveyard_cards(asker.controller).filter(|&card| q.chars(card).is(CardType::Land)).count() >= 4
        && meld::own_and_control_both_with(q, asker, CardType::Land, ARGOTH)
}

/// "Exile them, then meld them into Titania, Gaea Incarnate." (CR 701.42a, 713.1a, 608.2c)
fn exile_then_meld(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    meld::exile_then_meld_with(g, item, CardType::Land, ARGOTH)
}

/// "When Titania enters, return all land cards from your graveyard to the battlefield tapped.": all of them at once.
fn return_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::return_all_land_cards_from_graveyard_tapped(g, item.controller)
}

/// "Put four +1/+1 counters on target land you control. It becomes a 0/0 Elemental creature with haste. It's still a land." It
/// states no duration (CR 611.2a), so the land stays a creature: the type added rather than set (CR 205.1b), and the base 0/0 in
/// layer 7b under the counters of 7c. The Elemental subtype is read through the words of this text (CR 612.2).
fn animate_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(land, CounterKind::PlusOne, 4);
    g.end_sentence();
    let animation = Animation {
        power: 0,
        toughness: 0,
        colors: None,
        types: TypeSet::NONE,
        subtypes: &[g.words(item.object).subtype(Subtype::Elemental)],
        all_creature_types: false,
        replaces_creature_types: false,
        keywords: Keywords::of(&[Keyword::Haste]),
        ability: None,
    };
    animate(g, item.object, land, &animation, Duration::Indefinite);
    Ok(())
}

/// The meld card of Titania, Voice of Gaea and Argoth, Sanctum of Nature (CR 713.1a): a combined back face, which has no
/// characteristics outside the melded permanent (CR 713.1b). Reach, vigilance, trample and haste are core keywords.
pub static GAEA_INCARNATE: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        lands::power_and_toughness_are_lands_you_control,
        "Titania's power and toughness are each equal to the number of lands you control.",
    )
    .lost_pt(0, 0)],
    abilities: &[
        triggered(triggers::THIS_ENTERS, return_lands, "When Titania enters, return all land cards from your graveyard to the battlefield tapped."),
        ability(cost("{3}{G}"), animate_land, "{3}{G}: Put four +1/+1 counters on target land you control. It becomes a 0/0 Elemental creature with haste. It's still a land.")
            .targets(&[targets::LAND_YOU_CONTROL]),
    ],
    ..oracle::TITANIA_GAEA_INCARNATE
};

/// Reach is a core keyword.
pub static CARD: CardDef = CardDef {
    abilities: &[
        // CR 603.2c: the land cards put there together trigger it once.
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::land_cards_put_into_your_graveyard),
            |g, item| effects::gain_life(g, item, 2),
            "Whenever one or more land cards are put into your graveyard from anywhere, you gain 2 life.",
        )
        .once_per_batch(),
        triggered(triggers::YOUR_UPKEEP, exile_then_meld, "At the beginning of your upkeep, if there are four or more land cards in your graveyard and you both own and control Titania, Voice of Gaea and a land named Argoth, Sanctum of Nature, exile them, then meld them into Titania, Gaea Incarnate.")
            .condition(four_lands_and_both),
    ],
    meld: Some(Meld { with: ARGOTH, into: &GAEA_INCARNATE }),
    ..oracle::TITANIA_VOICE_OF_GAEA
};

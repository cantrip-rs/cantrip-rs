use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

// "Choose a Background" (CR 702.124k) does nothing in play: the deck rules read it from the Oracle text, as for Gut, True Soul Zealot.

/// "A 1/1 black Horror creature token" (CR 111.3).
static HORROR: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    ..token!(Horror)
};

/// "Whenever a player mills one or more creature cards" (CR 701.17a, 603.2c): each creature card a mill put into a graveyard, or
/// into exile in place of one (CR 701.17c). The player who milled it is the library's owner; the cards of one player's mill are
/// one triggering (`batch_by_data`), and players milling together are one each.
fn a_player_mills_a_creature_card(q: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    let Event::ZoneChange { new, from, to, reason: ZoneReason::Mill, .. } = event else { return None };
    let found = to.is(ZoneKind::Graveyard) || to.is(ZoneKind::Exile);
    (found && q.chars(*new).is(CardType::Creature)).then_some(Fired { subject: Target::None, data: [0, u32::from(from.player.0)] })
}

fn create_a_horror(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &HORROR, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, a_player_mills_a_creature_card),
            create_a_horror,
            "Hive Mind — Whenever a player mills one or more creature cards, you create a 1/1 black Horror creature token.",
        )
        .once_per_batch()
        .batch_by_data(),
        ability(cost("{1}").and(TAP), effects::target_player_mills::<3>, "{1}, {T}: Target player mills three cards.").targets(&[targets::PLAYER]),
    ],
    ..oracle::ZELLIX_SANITY_FLAYER
};

pub static EXTRA: &[&CardDef] = &[&HORROR];

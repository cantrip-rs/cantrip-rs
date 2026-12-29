use cantrip_api::*;
use cantrip_mechanics::{crew, effects, lands, library, triggers};
use cantrip_oracle as oracle;

const EXILE_COSIMA: Question = Question::new("Exile", "exile Cosima?", "", "Exile it", "Keep it");
const VOYAGE: Question = Question::new(
    "PutVoyageCounter",
    "put a voyage counter on Cosima?",
    "If you don't, it returns to the battlefield with a +1/+1 counter for each voyage counter, and you draw that many cards",
    "Put a counter",
    "Return it",
);

/// "You may exile Cosima. If you do, it gains ..." (CR 611.2c, 608.2c): the card exiled this way gains the ability for as long as it is
/// that object (CR 400.7). Exiled only by this: a Cosima that has left the battlefield can't be, and one that went elsewhere
/// instead gains nothing.
fn may_exile_cosima(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !g.is_on_battlefield(item.object) || !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&EXILE_COSIMA))? {
        return Ok(());
    }
    let ability = AbilityRef::delayed(g.card_id(&CARD), 0);
    let exiled = g.exile_all(&[item.object]);
    instruction(g, |g| {
        for card in exiled {
            if g.obj(card).zone.is(ZoneKind::Exile) {
                g.add_effect(item.object, card, EffectKind::AddAbility(ability), Duration::Indefinite);
            }
        }
    });
    Ok(())
}

fn cosima_is_exiled(q: &dyn Query, asker: &Asker) -> bool {
    q.obj(asker.source).zone.is(ZoneKind::Exile)
}

/// "You may put a voyage counter on it. If you don't, return Cosima to the battlefield with X +1/+1 counters on it and draw X cards":
/// X is counted on the exiled card as it leaves (CR 608.2h). Nothing is done once Cosima has left exile (CR 400.7, the ruling).
fn voyage_on_or_return(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !is_live(g, item.object) {
        return Ok(());
    }
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&VOYAGE))? {
        g.add_counters(item.object, CounterKind::Voyage, 1);
        return Ok(());
    }
    let x = g.obj(item.object).counters(CounterKind::Voyage);
    g.put_onto_battlefield_with_counters(item.object, item.controller, false, &[(CounterKind::PlusOne, x)])?;
    g.draw(item.controller, x as u32);
    Ok(())
}

/// "Whenever a Vehicle you control deals combat damage to a player", that player its subject and the damage its `data[0]`.
fn your_vehicle_damages_a_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::subtype_you_control_deal_combat_damage_to_player::<{ lands::sub(Subtype::Vehicle) }>(q, me, event)?;
    triggers::creature_you_control_deals_combat_damage_to_player_for_amount(q, me, event)
}

/// "That player exiles that many cards from the top of their library. You may play lands from among those cards for as long as they
/// remain exiled" (CR 305.1, 611.2a): as land plays, at the usual times, whatever becomes of The Omenkeel (the rulings). A spell among
/// them, or the spell face of a card whose other face is a land, isn't cast by it.
fn exile_that_many_and_play_the_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Player(player) = item.subject {
        let grant = PlayGrant { lands: true, spells: SpellsAllowed::None, ..PlayGrant::CAST };
        library::exile_top_may_play(g, player, item.data[0] as usize, item.controller, grant);
    }
    Ok(())
}

/// The Omenkeel, the modal double-faced card's back face (CR 712.3b).
pub static BACK: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::DAMAGE, your_vehicle_damages_a_player),
            exile_that_many_and_play_the_lands,
            "Whenever a Vehicle you control deals combat damage to a player, that player exiles that many cards from the top of their library. You may play lands from among those cards for as long as they remain exiled.",
        ),
        crew::crew(1, "Crew 1"),
    ],
    ..oracle::THE_OMENKEEL
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        may_exile_cosima,
        "At the beginning of your upkeep, you may exile Cosima. If you do, it gains \"Whenever a land you control enters, if Cosima is exiled, you may put a voyage counter on it. If you don't, return Cosima to the battlefield with X +1/+1 counters on it and draw X cards, where X is the number of voyage counters on it.\"",
    )],
    // The ability it gains works from exile, where it says Cosima is (CR 113.6b): "you" there is its owner (CR 108.4a, 109.5, 113.8).
    delayed: &[triggered(
        triggers::LANDFALL.functions_in(ZoneKinds::of(&[ZoneKind::Exile])),
        voyage_on_or_return,
        "Whenever a land you control enters, if Cosima is exiled, you may put a voyage counter on it. If you don't, return Cosima to the battlefield with X +1/+1 counters on it and draw X cards, where X is the number of voyage counters on it.",
    )
    .condition(cosima_is_exiled)],
    back: Some(&BACK),
    ..oracle::COSIMA_GOD_OF_THE_VOYAGE
};

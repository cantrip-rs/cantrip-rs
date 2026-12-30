use cantrip_api::pay::{Act, Does, PayRule, Take, Zones};
use cantrip_api::*;
use cantrip_mechanics::exile_for_less::exile_cards_from_hand_for_two_less_each;
use cantrip_mechanics::library;
use cantrip_mechanics::targets::filters;
use cantrip_mechanics::triggers::{this_attacks, this_dies};
use cantrip_oracle as oracle;

/// "As an additional cost to cast this spell, you may exile any number of creature cards from your graveyard. This spell costs {2} less to
/// cast for each card exiled this way." (CR 601.2b, 601.2f, 118.7a): the Marches' cost, from the graveyard, where Gorex itself, cast from
/// there, is none of them (CR 601.2a). They are exiled with the permanent the spell becomes (CR 607.2q).
static EXILE_FOR_LESS: PayRule = PayRule {
    does: Does::new(Act::Remove, Zones::GRAVEYARD, Zones::EXILE),
    takes: |q, p| {
        let from = p.graveyard(q);
        let those: Vec<ObjectId> = from.iter().copied().filter(|&c| p.passes(q, c)).collect();
        Take { rule: Selection::listed(Count::UpTo(count_u32(those.len())), &from, those).or_fewer(), from, slots: Vec::new() }
    },
    pay: |g, p, chosen| {
        match p.exile_link(g) {
            Some(by) => g.exile_with(chosen, by, false),
            None => g.exile_all(chosen),
        };
        Ok(Some(chosen.to_vec()))
    },
    ..exile_cards_from_hand_for_two_less_each(|_, _| "Exile any number of creature cards from your graveyard".into())
};

/// "Whenever Gorex attacks or dies" (CR 508.1m, 700.4, 603.10a).
fn this_attacks_or_dies(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    this_attacks(q, source, event).or_else(|| this_dies(q, source, event))
}

/// "Choose a card at random exiled with Gorex and put that card into its owner's hand." (CR 607.2a, 701.9b): of those this Gorex exiled
/// as it was cast, still in exile.
fn return_one_at_random(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = g.exiled_with(g.linked(item));
    if let Some(card) = library::random_of(g, &cards) {
        g.return_to_hand(&[card]);
    }
    Ok(())
}

// Deathtouch is the core's, read from the card's JSON.
pub static CARD: CardDef = CardDef {
    additional_cost: Some(Cost { parts: pay::PayParts::one_filtered(&EXILE_FOR_LESS, 0, filters::creature), ..Cost::NONE }),
    abilities: &[triggered(
        when(EventMask(EventMask::ATTACKS.0 | EventMask::ZONE_CHANGE.0), this_attacks_or_dies),
        return_one_at_random,
        "Whenever Gorex attacks or dies, choose a card at random exiled with Gorex and put that card into its owner's hand.",
    )],
    ..oracle::GOREX_THE_TOMBSHELL
};

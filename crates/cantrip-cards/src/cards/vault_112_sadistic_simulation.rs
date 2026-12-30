use cantrip_api::*;
use cantrip_mechanics::{choose, effects, hideaway_play, select, targets, top_of_library};
use cantrip_oracle as oracle;

/// "Tap up to one target creature and put a stun counter on it. You get {E}{E}." (CR 701.26a, 122.1d, 107.14, 608.2b): with no target
/// chosen the energy is still gotten; with one that has become illegal the ability doesn't resolve.
fn stun_and_get_two_energy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::tap_and_stun::<1>(g, item)?;
    g.end_sentence();
    effects::you_get_energy::<2>(g, item)
}

/// "Pay any amount of {E}. If you paid one or more {E} this way, shuffle your library, then exile that many cards from the top. You may
/// play one of those cards without paying its mana cost." (CR 107.14, 701.24a, 118.9, 608.2g): one is picked and played, or not, as this
/// resolves; the others stay in exile.
fn pay_to_shuffle_exile_and_play_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let paid = effects::pay_any_energy(g, item)?;
    if paid == 0 {
        return Ok(());
    }
    g.end_sentence();
    g.shuffle(you);
    g.end_sentence();
    let cards = top_of_library(g, you, paid as usize);
    let exiled: Vec<ObjectId> = g.exile_all(&cards).into_iter().filter(|&card| g.obj(card).zone.is(ZoneKind::Exile)).collect();
    g.end_sentence();
    match choose::select(g, you, item.object, Purpose::Play, exiled, select::cards(select::exactly(1)))?.first() {
        Some(&card) => hideaway_play::play_one(g, card, you),
        None => Ok(()),
    }
}

const STUN: &str = "I, II \u{2014} Tap up to one target creature and put a stun counter on it. You get {E}{E} (two energy counters).";

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, stun_and_get_two_energy, STUN).targets(&[targets::CREATURE.optional()]),
        chapter(2, stun_and_get_two_energy, STUN).targets(&[targets::CREATURE.optional()]),
        chapter(3, pay_to_shuffle_exile_and_play_one, "III \u{2014} Pay any amount of {E}. If you paid one or more {E} this way, shuffle your library, then exile that many cards from the top. You may play one of those cards without paying its mana cost."),
    ],
    ..oracle::VAULT_112_SADISTIC_SIMULATION
};

use cantrip_api::*;
use cantrip_mechanics::{effects, targets, top_of_library, triggers};
use cantrip_oracle as oracle;

const GET_ENERGY: Question = Question::new("GetEnergy", "get two energy?", "If you don't, you may play the exiled card this turn", "Get {E}{E}", "Don't");

/// "Exile the top card of your library. You may get {E}{E}. If you don't, you may play that card this turn." (CR 701.13a, 608.2d, 611.2a):
/// the card is seen before the choice, which is offered with an empty library too, but not to a player who can't get counters (Solemnity,
/// CR 101.2): that one doesn't, and may play the card. A card that did not reach exile cannot be played.
fn exile_top_then_energy_or_play_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let top = top_of_library(g, you, 1);
    let exiled = g.exile_all(&top);
    g.end_sentence();
    if g.can_get_counters(you, PlayerCounter::Energy) && effects::ask_may(g, you, item.object, Purpose::Ask(&GET_ENERGY))? {
        g.change_energy(you, 2);
        return Ok(());
    }
    for card in exiled {
        if g.obj(card).zone.is(ZoneKind::Exile) {
            g.allow_play(card, you, PlayGrant { lands: true, expiry: Expiry::EndOfTurn, ..PlayGrant::CAST });
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            exile_top_then_energy_or_play_it,
            "Whenever this creature attacks, exile the top card of your library. You may get {E}{E} (two energy counters). If you don't, you may play that card this turn.",
        ),
        ability(TAP.and(Cost::pay_energy(3)), effects::damage_first_target::<3>, "{T}, Pay {E}{E}{E}: This creature deals 3 damage to any target.")
            .targets(&[targets::ANY]),
    ],
    ..oracle::SYNTH_ERADICATOR
};

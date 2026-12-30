use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, targets, top_of_library};
use cantrip_oracle as oracle;

/// The cards not chosen stay in exile (its ruling).
fn interrogate_them(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let exiled: Vec<ObjectId> = {
        let top = top_of_library(g, opponent, 3);
        g.exile_all(&top).into_iter().filter(|&card| g.obj(card).zone.is(ZoneKind::Exile)).collect()
    };
    g.end_sentence();
    if let Some(&card) = choose::select(g, item.controller, item.object, Purpose::Play, exiled, select::CARD)?.first() {
        g.allow_play(card, item.controller, PlayGrant { lands: true, any_color: true, expiry: Expiry::EndOfYourNextTurn, ..PlayGrant::CAST });
    }
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(effects::destroy_first_target, "Break Their Chains \u{2014} Destroy target artifact.").targets(&[targets::ARTIFACT]),
    mode(
        interrogate_them,
        "Interrogate Them \u{2014} Exile the top three cards of target opponent's library. Choose one of them. Until the end of your next turn, you may play that card, and you may spend mana as though it were mana of any color to cast it.",
    )
    .targets(&[targets::OPPONENT]),
]);

pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    ..oracle::YOU_FIND_SOME_PRISONERS
};

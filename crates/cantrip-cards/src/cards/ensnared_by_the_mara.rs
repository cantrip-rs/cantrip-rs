use cantrip_api::*;
use cantrip_mechanics::{choose, library, top_of_library, villainous};
use cantrip_oracle as oracle;

/// The two options of the villainous choice, as the player facing it reads them (`labels`).
const A_CARD_FOR_THE_CASTER: u8 = 0;
const FOUR_CARDS_AND_DAMAGE: u8 = 1;

/// "Each opponent faces a villainous choice — They exile cards from the top of their library until they exile a nonland card, then you
/// may cast that card without paying its mana cost, or that player exiles the top four cards of their library and Ensnared by the Mara
/// deals damage equal to the total mana value of those exiled cards to that player" (CR 701.55, 608.2g, 118.9, 202.3): each opponent in
/// turn order, everything one's choice says done before the next one's choice (CR 701.55d). Only cards that reached exile are
/// among "those exiled cards" (CR 614.6).
fn each_opponent_faces_the_choice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = item.ability.card;
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| g.state().opponents(item.controller).any(|o| o == p)).collect();
    let options = [Label::Card(card, A_CARD_FOR_THE_CASTER), Label::Card(card, FOUR_CARDS_AND_DAMAGE)];
    villainous::each_faces_a_choice(g, item, &opponents, options, |g, opponent, chosen| {
        if chosen == A_CARD_FOR_THE_CASTER {
            let Some(nonland) = library::exile_until_any_nonland(g, opponent, None) else { return Ok(()) };
            g.end_sentence();
            return choose::cast_up_to_free(g, item.controller, item.object, &[nonland], 1);
        }
        let top = top_of_library(g, opponent, 4);
        let exiled = g.exile_all(&top);
        let total: u32 = exiled.iter().filter(|&&id| g.obj(id).zone.is(ZoneKind::Exile)).map(|&id| g.mana_value(id)).sum();
        g.damage(item.object, Target::Player(opponent), total);
        Ok(())
    })
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], each_opponent_faces_the_choice),
    labels: &[
        "Exile cards from the top of your library until you exile a nonland card, then Ensnared by the Mara's controller may cast that card without paying its mana cost",
        "Exile the top four cards of your library and be dealt damage equal to the total mana value of those cards",
    ],
    ..oracle::ENSNARED_BY_THE_MARA
};

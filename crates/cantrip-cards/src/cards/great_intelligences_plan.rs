use cantrip_api::*;
use cantrip_mechanics::{choose, effects, targets, villainous};
use cantrip_oracle as oracle;

/// The two options of the villainous choice, as the player facing it reads them (`labels`).
const DISCARD_THREE: u8 = 0;
const A_FREE_SPELL: u8 = 1;

/// "Draw three cards. Then target opponent faces a villainous choice — They discard three cards, or you may cast a spell from your hand
/// without paying its mana cost" (CR 121.1, 701.55, 118.9, 608.2g): the spell may be a card just drawn, and a player with fewer than
/// three cards, or none, may still choose to discard (CR 701.55b).
fn draw_three_then_a_choice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 3)?;
    g.end_sentence();
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let card = item.ability.card;
    let options = [Label::Card(card, DISCARD_THREE), Label::Card(card, A_FREE_SPELL)];
    villainous::each_faces_a_choice(g, item, &[opponent], options, |g, opponent, chosen| {
        if chosen == DISCARD_THREE {
            cantrip_mechanics::discard_chosen(g, opponent, item.object, 3)?;
            return Ok(());
        }
        choose::may_cast_from_hand_free(g, item.controller, item.object, "", |_, _, _| true)
    })
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], draw_three_then_a_choice),
    labels: &["Discard three cards", "Great Intelligence's Plan's controller may cast a spell from their hand without paying its mana cost"],
    ..oracle::GREAT_INTELLIGENCES_PLAN
};

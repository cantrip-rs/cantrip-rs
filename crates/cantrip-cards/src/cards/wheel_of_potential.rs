use cantrip_api::*;
use cantrip_mechanics::{effects, players};
use cantrip_oracle as oracle;

const WHEEL: Question = Question::new(
    "ExileHandToDraw",
    "exile your hand and draw a card for each energy paid?",
    "You may exile even an empty hand",
    "Exile hand and draw",
    "Keep hand",
)
.no_default();

/// "You get {E}{E}{E}, then you may pay any amount of {E}. Each player may exile their hand and draw a number of cards equal to the amount
/// of {E} paid this way. If seven or more {E} was paid this way, you may play cards you own exiled this way until the end of your next
/// turn." (CR 107.14, 101.4, 121.2c, 611.2a): each player decides in turn order, the hands are exiled together, then each draws; a player
/// who can't draw that many is not offered it (CR 121.2b). Paying none leaves the wheel, for no cards.
fn wheel(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    effects::you_get_energy::<3>(g, item)?;
    g.end_sentence();
    let paid = effects::pay_any_energy(g, item)?;
    g.end_sentence();
    let order: Vec<PlayerId> = g.state().apnap().collect();
    let mut willing = Vec::new();
    players::each_in_turn(g, &order, |g, player| {
        if !g.cant_draw(player, paid) && effects::ask_may(g, player, item.object, Purpose::Ask(&WHEEL))? {
            willing.push(player);
        }
        Ok(())
    })?;
    let hands: Vec<ObjectId> = willing.iter().flat_map(|&p| g.state().zone(Zone::hand(p)).to_vec()).collect();
    let exiled = g.exile_all(&hands);
    for &player in &willing {
        g.draw(player, paid);
    }
    g.end_sentence();
    if paid >= 7 {
        for card in exiled {
            if g.obj(card).owner == you && g.obj(card).zone.is(ZoneKind::Exile) {
                g.allow_play(card, you, PlayGrant { lands: true, expiry: Expiry::EndOfYourNextTurn, ..PlayGrant::CAST });
            }
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], wheel), ..oracle::WHEEL_OF_POTENTIAL };

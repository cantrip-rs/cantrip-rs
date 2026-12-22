use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::gift;
use cantrip_oracle as oracle;

/// You and permanents you control gain hexproof until end of turn. If the gift was promised, permanents you control
/// also gain indestructible until end of turn. The permanents are those you control as it resolves, fixed then
/// (CR 611.2c); the gift itself was given by the rules before this runs (CR 702.174j).
fn protect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::you_and_permanents_gain_hexproof_until_end_of_turn(g, item);
    if item.gift.is_some() {
        let you = item.controller;
        // A sentence ends (CR 608.2c): the state triggers judge what it did before the next (`Game::end_sentence`).
        g.end_sentence();
        let permanents = g.permanents_of(you);
        instruction(g, |g| {
            for permanent in permanents {
                effects::gain_until_end_of_turn(g, item.object, permanent, Keyword::Indestructible);
            }
        });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], protect),
    gift: Some(gift::CARD),
    ..oracle::DAWNS_TRUCE
};

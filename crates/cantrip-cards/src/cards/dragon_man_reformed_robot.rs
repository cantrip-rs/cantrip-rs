use cantrip_api::*;
use cantrip_mechanics::cast_from_your_graveyard;
use cantrip_oracle as oracle;

/// "Dragon Man's power is equal to the greatest mana value among noncreature permanents you control and noncreature cards in your
/// graveyard" (CR 208.2a, 202.3, 604.3): a characteristic-defining ability in layer 7a, working in every zone; "you" is the card's
/// controller (CR 109.5), and with no such object the greatest mana value is 0.
fn power_is_greatest_mana_value_of_your_noncreature_permanents_and_graveyard_cards(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let you = q.controller(source);
    let permanents = q.state().battlefield().iter().copied().filter(|&id| q.controller(id) == you && !q.chars(id).is(CardType::Creature));
    let graveyard = q.state().graveyard_cards(you).filter(|&card| !q.chars(card).is(CardType::Creature));
    let greatest = permanents.chain(graveyard).map(|id| q.mana_value(id, &q.chars(id))).max().unwrap_or(0);
    chars.power = Some(greatest as i32);
}

pub static CARD: CardDef = CardDef {
    statics: &[
        characteristic_defining(
            Layer::PtDefine,
            power_is_greatest_mana_value_of_your_noncreature_permanents_and_graveyard_cards,
            "Dragon Man's power is equal to the greatest mana value among noncreature permanents you control and noncreature cards in your graveyard.",
        )
        .lost_pt(0, 5),
    ],
    // "You may cast this card from your graveyard by discarding a card in addition to paying its other costs" (CR 113.6e-f, 601.3,
    // 118.8): the same permission as Alien Symbiosis's, with a card discarded on top of the costs it has.
    exile_casts: &[ExileCast {
        text: "Cast from your graveyard by discarding a card",
        additional: discard_cards(1),
        ..cast_from_your_graveyard::PERMISSION
    }],
    ..oracle::DRAGON_MAN_REFORMED_ROBOT
};

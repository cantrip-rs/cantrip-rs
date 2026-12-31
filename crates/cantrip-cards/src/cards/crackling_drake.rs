use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Crackling Drake's power is equal to the total number of instant and sorcery cards you own in exile and in your graveyard."
/// (CR 604.3, layer 7a, 108.3): a characteristic-defining ability, so it holds in every zone; "you" is the Drake's controller, or
/// its owner where it has none (CR 109.5). A card face down in exile has no types to count (CR 406.3a), and a token or a copy of a
/// spell is no card.
fn power(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let you = view.controller(source);
    let count = [Zone::exile(you), Zone::graveyard(you)]
        .into_iter()
        .flat_map(|zone| view.state().zone(zone).iter().copied())
        .filter(|&card| view.state().obj(card).is_card() && (view.chars(card).is(CardType::Instant) || view.chars(card).is(CardType::Sorcery)))
        .count();
    chars.power = Some(count as i32);
}

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        power,
        "Crackling Drake's power is equal to the total number of instant and sorcery cards you own in exile and in your graveyard.",
    )
    .lost_pt(0, 4)],
    abilities: &[triggered(triggers::THIS_ENTERS, |g, item| effects::draw(g, item, 1), "When this creature enters, draw a card.")],
    ..oracle::CRACKLING_DRAKE
};

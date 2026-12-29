use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

/// "Abomination of Llanowar's power and toughness are each equal to the number of Elves you control plus the number of Elf
/// cards in your graveyard." (CR 604.3): a characteristic-defining ability, so it applies in every zone (ruling 2020-11-10).
/// "Elf" alone takes in a permanent or a card of any type (CR 205.3), so it counts itself where it is an Elf, on the
/// battlefield or in the graveyard. Off the battlefield and stack "you" is the owner (CR 108.4a).
fn elves_you_control_and_elf_cards_in_your_graveyard(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let elf = q.words(source).subtype(Subtype::Elf);
    let state = q.state();
    let in_graveyard = state.graveyard_cards(q.controller(source)).filter(|&card| q.chars(card).has_subtype(elf)).count() as i32;
    let count = lands::count_you_control(q, source, &|c| c.has_subtype(elf)) + in_graveyard;
    chars.power = Some(count);
    chars.toughness = Some(count);
}

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        elves_you_control_and_elf_cards_in_your_graveyard,
        "Abomination of Llanowar's power and toughness are each equal to the number of Elves you control plus the number of Elf cards in your graveyard.",
    )
    .lost_pt(0, 0)],
    ..oracle::ABOMINATION_OF_LLANOWAR
};

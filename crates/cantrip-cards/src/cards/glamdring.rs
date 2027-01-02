use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::triggers::EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT;
use cantrip_mechanics::{choose, statics};
use cantrip_oracle as oracle;

const STATIC_TEXT: &str = "Equipped creature has first strike and gets +1/+0 for each instant and sorcery card in your graveyard.";

/// "Gets +1/+0 for each instant and sorcery card in your graveyard" (CR 613.4c): "your" is the Equipment's controller, counted
/// each time the layers are.
fn plus_instant_and_sorcery_cards_in_your_graveyard_power(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let x = statics::instant_and_sorcery_cards_in_your_graveyard(q, source) as i32;
    chars.power = chars.power.map(|v| v + x);
}

/// "You may cast an instant or sorcery spell from your hand with mana value less than or equal to that damage without paying its
/// mana cost" (CR 608.2g, 118.9): the spell's type and mana value are those of the face cast, X being 0 (CR 107.3b). "That
/// damage" is what the trigger carried from the event.
fn cast_free_within_that_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let damage = item.matched_damage_amount();
    choose::may_cast_from_hand_free(g, you, item.object, "instant or sorcery spell", |g, card, way| {
        let spell = g.chars_as_cast(card, way.way, you);
        (spell.is(CardType::Instant) || spell.is(CardType::Sorcery)) && way.mana_value <= damage
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            cast_free_within_that_damage,
            "Whenever equipped creature deals combat damage to a player, you may cast an instant or sorcery spell from your hand with mana value less than or equal to that damage without paying its mana cost.",
        )
        .damage_amount(),
        equip(mana("{3}"), "Equip {3}"),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, statics::have_first_strike, STATIC_TEXT),
        static_ability(Layer::PtModify, attached_object, plus_instant_and_sorcery_cards_in_your_graveyard_power, STATIC_TEXT).continues(),
    ],
    ..oracle::GLAMDRING
};

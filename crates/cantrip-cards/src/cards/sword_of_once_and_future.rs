use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::{choose, effects, protection, statics, triggers};
use cantrip_oracle as oracle;

/// "Equipped creature ... has protection from blue and from black." (CR 702.16, layer 6): the first part of the one effect the
/// +2/+2 continues (CR 613.6).
fn protection_from_blue_and_black(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    protection::from_color::<{ Color::Blue as u8 }>(view, source, chars);
    protection::from_color::<{ Color::Black as u8 }>(view, source, chars);
}

/// "Surveil 2. Then you may cast an instant or sorcery spell with mana value 2 or less from your graveyard without paying its mana
/// cost. If that spell would be put into your graveyard, exile it instead." (CR 701.25, 608.2g, 118.9, 614.1a): no target; the
/// card is chosen after the surveil and cast as this resolves, judged as the spell it would be (CR 601.3e), its X 0 (CR 107.3b).
fn surveil_then_cast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::surveil(g, item, 2)?;
    g.end_sentence();
    let you = item.controller;
    let cards: Vec<ObjectId> = g.state().graveyard_cards(you).collect();
    let terms = CastTerms { instead: Some(ManaCost::ZERO), exile_instead: ExileInstead::Spell, ..CastTerms::default() };
    choose::cast_up_to_among(g, you, item.object, Purpose::CastFree, &cards, 1, terms, |g, card, way| {
        let spell = g.chars_as_cast(card, way.way, you);
        (spell.is(CardType::Instant) || spell.is(CardType::Sorcery)) && way.mana_value <= 2
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER,
            surveil_then_cast,
            "Whenever equipped creature deals combat damage to a player, surveil 2. Then you may cast an instant or sorcery spell with mana value 2 or less from your graveyard without paying its mana cost. If that spell would be put into your graveyard, exile it instead.",
        ),
        equip(mana("{2}"), "Equip {2}"),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, protection_from_blue_and_black, "Equipped creature has protection from blue and from black."),
        static_ability(Layer::PtModify, attached_object, statics::plus_pt::<2, 2>, "Equipped creature gets +2/+2.").continues(),
    ],
    ..oracle::SWORD_OF_ONCE_AND_FUTURE
};

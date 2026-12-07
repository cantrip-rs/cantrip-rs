use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::{discard_chosen, effects, protection, statics, triggers};
use cantrip_oracle as oracle;

/// "Equipped creature gets +2/+2 and has protection from black and from green." (CR 702.16, layer 6): this static grants
/// only the protection part; the +2/+2 lives on its own PtModify static.
fn protection_from_black_and_green(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    protection::from_color::<{ Color::Black as u8 }>(view, source, chars);
    protection::from_color::<{ Color::Green as u8 }>(view, source, chars);
}

/// "Whenever equipped creature deals combat damage to a player, that player discards a card and you untap all lands you
/// control." (CR 608.2c, 701.9a, 701.26b): the damaged player (the trigger's subject) chooses and discards, then the
/// controller untaps their lands whether or not a card was discarded.
fn that_player_discards_and_you_untap_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    item.subject.player().map(|player| discard_chosen(g, player, item.object, 1)).transpose()?;
    effects::untap_all_lands_you_control(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER,
            that_player_discards_and_you_untap_lands,
            "Whenever equipped creature deals combat damage to a player, that player discards a card and you untap all lands you control.",
        ),
        equip(mana("{2}"), "Equip {2}"),
    ],
    statics: &[
        static_ability(Layer::PtModify, attached_object, statics::plus_pt::<2, 2>, "Equipped creature gets +2/+2."),
        static_ability(Layer::Ability, attached_object, protection_from_black_and_green, "has protection from black and from green."),
    ],
    ..oracle::SWORD_OF_FEAST_AND_FAMINE
};

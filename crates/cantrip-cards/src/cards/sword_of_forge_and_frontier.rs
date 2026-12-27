use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::{library, protection, statics, triggers};
use cantrip_oracle as oracle;

/// "Equipped creature ... has protection from red and from green." (CR 702.16, layer 6): the first part of the one effect the
/// +2/+2 continues (CR 613.6).
fn protection_from_red_and_green(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    protection::from_color::<{ Color::Red as u8 }>(view, source, chars);
    protection::from_color::<{ Color::Green as u8 }>(view, source, chars);
}

/// "Exile the top two cards of your library. You may play those cards this turn. You may play an additional land this turn."
/// (CR 601.3, 305.2): the land is one more than any other such effect allows (the ruling).
fn exile_two_to_play_and_an_additional_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::exile_top_play_this_turn(g, item.controller, 2);
    g.end_sentence();
    g.additional_land_plays(item, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER,
            exile_two_to_play_and_an_additional_land,
            "Whenever equipped creature deals combat damage to a player, exile the top two cards of your library. You may play those cards this turn. You may play an additional land this turn.",
        ),
        equip(mana("{2}"), "Equip {2}"),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, protection_from_red_and_green, "Equipped creature has protection from red and from green."),
        static_ability(Layer::PtModify, attached_object, statics::plus_pt::<2, 2>, "Equipped creature gets +2/+2.").continues(),
    ],
    ..oracle::SWORD_OF_FORGE_AND_FRONTIER
};

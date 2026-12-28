use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::library::may_search_library_and_or_graveyard_named_to_hand;
use cantrip_mechanics::statics::{have_trample, plus_pt};
use cantrip_mechanics::{named_card_search, triggers};
use cantrip_oracle as oracle;

/// "When this Equipment enters, you may search your library and/or graveyard for a card named Eivor, Battle-Ready, reveal it, and put it into
/// your hand. If you search your library this way, shuffle." (CR 701.23, 701.20a, 701.24): the shared may search. The equipped creature
/// gets +2/+0 and has trample (CR 613.4c, 613.1f), and equip {2} is CR 702.6.
fn enters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (may, ask, rule) = named_card_search!("Eivor, Battle-Ready");
    may_search_library_and_or_graveyard_named_to_hand(g, item.controller, item.object, may, ask, rule)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            enters,
            "When this Equipment enters, you may search your library and/or graveyard for a card named Eivor, Battle-Ready, reveal it, and put it into your hand. If you search your library this way, shuffle.",
        ),
        equip(mana("{2}"), "Equip {2}"),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_trample, "Equipped creature gets +2/+0 and has trample."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<2, 0>, "Equipped creature gets +2/+0 and has trample.").continues(),
    ],
    ..oracle::RAVEN_CLAN_WAR_AXE
};

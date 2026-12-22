use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::attach::equip;
use cantrip_mechanics::attach::LIVING_WEAPON;
use cantrip_mechanics::lands::may_fetch_basic;
use cantrip_mechanics::statics::plus_pt;
use cantrip_mechanics::triggers::EQUIPPED_CREATURE_ATTACKS;
use cantrip_oracle as oracle;

/// "Whenever equipped creature attacks, you may search your library for a basic land card, put it onto the battlefield
/// tapped, then shuffle" (CR 701.23): "you" is Bitterthorn's controller, the ability's controller (CR 113.8); declining
/// skips the search and the shuffle.
fn fetch_a_basic(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    may_fetch_basic(g, item.controller, item.object, true)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        LIVING_WEAPON,
        triggered(
            EQUIPPED_CREATURE_ATTACKS,
            fetch_a_basic,
            "Whenever equipped creature attacks, you may search your library for a basic land card, put it onto the battlefield tapped, then shuffle.",
        ),
        equip(mana("{3}"), "Equip {3}"),
    ],
    statics: &[
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 1>, "Equipped creature gets +1/+1."),
    ],
    ..oracle::BITTERTHORN_NISSAS_ANIMUS
};

pub static EXTRA: &[&CardDef] = &[&cantrip_mechanics::tokens::GERM];

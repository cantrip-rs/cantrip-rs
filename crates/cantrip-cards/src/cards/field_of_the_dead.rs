use cantrip_api::*;
use cantrip_mechanics::mana::enters_tapped;
use cantrip_mechanics::tokens::create_zombies;
use cantrip_mechanics::triggers::LANDFALL;
use cantrip_mechanics::{lands, tokens};
use cantrip_oracle as oracle;

/// "if you control seven or more lands with different names" (CR 603.4, 201.2a-b): an intervening "if", asked as the land
/// enters and again as the trigger resolves; the count includes the entering land (ruling 2019-07-12), which is already on the
/// battlefield when it is asked, and a land counts once per name however many lands carry it.
fn seven_differently_named_lands(q: &dyn Query, asker: &Asker) -> bool {
    lands::differently_named_lands(q, asker.controller) >= 7
}

/// "Whenever this land or another land you control enters, ...": a land entering under your control, itself included (CR 603.6a: the newcomer is checked too).
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        triggered(
            LANDFALL,
            create_zombies::<1>,
            "Whenever this land or another land you control enters, if you control seven or more lands with different names, create a 2/2 black Zombie creature token.",
        )
        .condition(seven_differently_named_lands),
    ],
    enters: Some(enters_tapped),
    ..oracle::FIELD_OF_THE_DEAD
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];

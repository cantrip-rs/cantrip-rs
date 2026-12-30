use cantrip_api::*;
use cantrip_mechanics::{commander, lands, mana};
use cantrip_oracle as oracle;

/// "X is the greatest mana value among your commanders" (CR 903.3, 608.2h): the commanders you own wherever they are (the rulings), so
/// one in exile or the graveyard counts too. Read as the ability resolves; 0 without one.
fn becomes_x_x_plant(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let commanders: Vec<ObjectId> = commander::owned_by(g.state(), item.controller).collect();
    let x = commanders.iter().map(|&id| g.mana_value(id)).max().unwrap_or(0) as i32;
    lands::becomes_creature_until_end_of_turn(g, item, (x, x), ColorSet::of(Color::Green), Subtype::Plant, Keywords::of(&[Keyword::Reach]));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(
            TAP,
            add_by(mana::add_one_mana_of_any_type_a_land_you_control_could_produce),
            "{T}: Add one mana of any type that a land you control could produce.",
        ),
        ability(
            cost("{3}"),
            becomes_x_x_plant,
            "{3}: Until end of turn, this land becomes an X/X green Plant creature with reach, where X is the greatest mana value among your commanders. It's still a land.",
        ),
    ],
    ..oracle::CACTUS_PRESERVE
};

use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// The X/X black Nightmare Horror creature token (CR 111.1, 111.4); its size is given as it is made.
pub static NIGHTMARE_HORROR: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    ..token!(Nightmare Horror)
};

/// "This Saga deals 2 damage to each opponent and you gain 2 life." (CR 120.3, 119.3): chapters I and II.
fn drain_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_opponent_and_gain_life(g, item, 2)
}

/// "Create an X/X black Nightmare Horror creature token, where X is half your life total, rounded up. It deals X damage to you."
/// (CR 608.2c, 107.1a): X is counted once, from your life total as the chapter resolves. The token deals that X, whatever changes
/// its own size (ruling 2018-04-27). A life total below 0 makes X below 0: the size is that X, the damage none (CR 107.1b).
/// Should more than one token be made (Doubling Season), each of them deals the damage.
fn create_horror_and_take_its_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = (g.state().player(item.controller).life + 1).div_euclid(2);
    let made = tokens::create_sized(g, item.object, item.controller, &NIGHTMARE_HORROR, (x, x), 1)?;
    g.end_sentence();
    let hits: Vec<(ObjectId, Target, u32)> = made.iter().map(|&horror| (horror, Target::Player(item.controller), x.max(0) as u32)).collect();
    g.damage_together(&hits);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, drain_two, "I \u{2014} This Saga deals 2 damage to each opponent and you gain 2 life."),
        chapter(2, drain_two, "II \u{2014} This Saga deals 2 damage to each opponent and you gain 2 life."),
        chapter(
            3,
            create_horror_and_take_its_damage,
            "III \u{2014} Create an X/X black Nightmare Horror creature token, where X is half your life total, rounded up. It deals X damage to you.",
        ),
    ],
    ..oracle::CHAINERS_TORMENT
};

pub static EXTRA: &[&CardDef] = &[&NIGHTMARE_HORROR];

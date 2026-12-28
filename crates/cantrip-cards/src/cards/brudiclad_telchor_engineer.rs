use cantrip_api::*;
use cantrip_mechanics::{choose, copy, select, statics, tokens, triggers};
use cantrip_oracle as oracle;

/// The 2/1 blue Phyrexian Myr artifact creature token it makes.
static PHYREXIAN_MYR: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Blue)),
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    power: Some(2),
    toughness: Some(1),
    ..token!(Phyrexian Myr)
};

/// "Create a 2/1 blue Phyrexian Myr artifact creature token. Then you may choose a token you control. If you do, each other token
/// you control becomes a copy of that token" (CR 608.2c-d, 707.2): any token, the new one or one that is no creature, and none is
/// targeted. The copies last (CR 611.2a), and a token that enters later is not affected (CR 611.2c).
fn create_a_myr_then_tokens_become_copies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    tokens::create(g, you, &PHYREXIAN_MYR, 1)?;
    let tokens: Vec<ObjectId> = g.permanents_of(you).into_iter().filter(|&id| g.obj(id).token).collect();
    let rule = Selection::new(select::up_to(1)).called("token");
    let Some(&original) = choose::select(g, you, item.object, Purpose::CopyWhich, tokens.clone(), rule)?.first() else { return Ok(()) };
    let others: Vec<ObjectId> = tokens.into_iter().filter(|&id| id != original).collect();
    let values = g.copiable_values(original);
    copy::become_copies(g, item.object, &others, values, values, Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        create_a_myr_then_tokens_become_copies,
        "At the beginning of combat on your turn, create a 2/1 blue Phyrexian Myr artifact creature token. Then you may choose a token you control. If you do, each other token you control becomes a copy of that token.",
    )],
    statics: &[static_ability(Layer::Ability, statics::your_creature_tokens, statics::have_haste, "Creature tokens you control have haste.")],
    ..oracle::BRUDICLAD_TELCHOR_ENGINEER
};

pub static EXTRA: &[&CardDef] = &[&PHYREXIAN_MYR];

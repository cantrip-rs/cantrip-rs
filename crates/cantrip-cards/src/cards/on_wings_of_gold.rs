use cantrip_api::*;
use cantrip_mechanics::{statics, tokens, triggers};
use cantrip_oracle as oracle;

/// The 1/1 white Zombie creature token (CR 111.1, 111.4).
pub static WHITE_ZOMBIE: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    ..token!(Zombie)
};

/// "Creatures you control that are Zombies and/or tokens" (CR 111.1, 613.1): your creatures that are a Zombie (the word read
/// through this card's text, CR 612), a token, or both.
fn your_zombies_and_tokens(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::your_creatures(q, source, affected, so_far)
        && (q.state().obj(affected).token || so_far.has_subtype(q.words(source).subtype(Subtype::Zombie)))
}

/// "Create a 1/1 white Zombie creature token."
fn create_a_white_zombie(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &WHITE_ZOMBIE, 1)?;
    Ok(())
}

/// "Creatures you control that are Zombies and/or tokens get +1/+1 and have flying." is one effect in two layers (CR 613.6).
/// "Whenever one or more cards leave your graveyard" (CR 603.2c): once for the cards that leave together.
pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, your_zombies_and_tokens, statics::have_flying, "Creatures you control that are Zombies and/or tokens have flying."),
        static_ability(Layer::PtModify, your_zombies_and_tokens, statics::plus_pt::<1, 1>, "Creatures you control that are Zombies and/or tokens get +1/+1.")
            .continues(),
    ],
    abilities: &[triggered(
        triggers::CARDS_LEAVE_YOUR_GRAVEYARD,
        create_a_white_zombie,
        "Whenever one or more cards leave your graveyard, create a 1/1 white Zombie creature token.",
    )
    .once_per_batch()],
    ..oracle::ON_WINGS_OF_GOLD
};

pub static EXTRA: &[&CardDef] = &[&WHITE_ZOMBIE];

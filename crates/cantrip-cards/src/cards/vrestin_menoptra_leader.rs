use cantrip_api::*;
use cantrip_mechanics::{effects, lands, tokens, triggers};
use cantrip_oracle as oracle;

/// The 1/1 green and white Alien Insect creature token with flying (CR 111.4).
pub static ALIEN_INSECT: CardDef = CardDef {
    colors: Some(ColorSet(ColorSet::of(Color::Green).0 | ColorSet::of(Color::White).0)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Flying]),
    text: "Flying",
    ..token!(Alien Insect)
};

/// "Create X 1/1 green and white Alien Insect creature tokens with flying." (CR 107.3m, 111.1): the X Vrestin was cast with, 0 if it
/// entered some other way.
fn create_x_alien_insects(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &ALIEN_INSECT, item.counted as u32)?;
    Ok(())
}

/// "Put a +1/+1 counter on each of them." (CR 603.2c, 122.1): the Insects that attacked, those still on the battlefield, at once.
fn a_counter_on_each_of_them(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let there: Vec<ObjectId> = g.event_objects(item).iter().copied().filter(|&id| g.is_on_battlefield(id)).collect();
    effects::counters_on_each(g, &there, CounterKind::PlusOne, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_x_counters::<{ CounterKind::PlusOne as usize }>),
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            create_x_alien_insects,
            "When Vrestin enters, create X 1/1 green and white Alien Insect creature tokens with flying.",
        ),
        triggered(
            when_asked(EventMask::ATTACKS, triggers::you_attack_with_a_creature_of_subtype::<{ lands::sub(Subtype::Insect) }>),
            a_counter_on_each_of_them,
            "Whenever you attack with one or more Insects, put a +1/+1 counter on each of them.",
        )
        .once_per_batch(),
    ],
    ..oracle::VRESTIN_MENOPTRA_LEADER
};

pub static EXTRA: &[&CardDef] = &[&ALIEN_INSECT];

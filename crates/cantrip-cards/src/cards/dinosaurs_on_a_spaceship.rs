use cantrip_api::*;
use cantrip_mechanics::{lands, statics, suspend, tokens, triggers};
use cantrip_oracle as oracle;

/// The 2/2 red and white Dinosaur creature token with flying and haste.
static DINOSAUR: CardDef = CardDef {
    colors: Some(ColorSet(ColorSet::of(Color::Red).0 | ColorSet::of(Color::White).0)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    keywords: Keywords::of(&[Keyword::Flying, Keyword::Haste]),
    text: "Flying, haste",
    ..token!(Dinosaur)
};

fn create_a_dinosaur(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &DINOSAUR, 1)?;
    Ok(())
}

fn have_vigilance_and_trample(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    statics::have_vigilance(q, source, chars);
    statics::have_trample(q, source, chars);
}

const DINOSAURS: &str = "Other Dinosaurs you control get +1/+1 and have vigilance and trample.";

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, statics::other_of_subtype_you_control::<{ lands::sub(Subtype::Dinosaur) }>, have_vigilance_and_trample, DINOSAURS),
        static_ability(Layer::PtModify, statics::other_of_subtype_you_control::<{ lands::sub(Subtype::Dinosaur) }>, statics::plus_pt::<1, 1>, DINOSAURS)
            .continues(),
    ],
    abilities: &[
        suspend::ability(mana("{3}{R}{W}"), "Suspend 4\u{2014}{3}{R}{W}"),
        triggered(
            triggers::TIME_COUNTER_REMOVED_FROM_THIS_IN_EXILE,
            create_a_dinosaur,
            "Whenever a time counter is removed from this card while it's exiled, create a 2/2 red and white Dinosaur creature token with flying and haste.",
        ),
    ],
    suspend: Some(SuspendDef { count: 4, cost: mana("{3}{R}{W}") }),
    ..oracle::DINOSAURS_ON_A_SPACESHIP
};

pub static EXTRA: &[&CardDef] = &[&DINOSAUR];

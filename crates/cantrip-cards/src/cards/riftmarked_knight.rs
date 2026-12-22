use cantrip_api::*;
use cantrip_mechanics::{flanking, suspend, tokens, triggers};
use cantrip_oracle as oracle;

/// The 2/2 black Knight creature token with flanking, protection from white, and haste.
static KNIGHT: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    keywords: Keywords::of(&[Keyword::Haste]),
    protection: ColorSet::of(Color::White),
    abilities: &[flanking::TRIGGER],
    text: "Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets -1/-1 until end of turn.)\nProtection from white\nHaste",
    ..token!(Knight)
};

/// "Create a 2/2 black Knight creature token ..." (CR 111.1).
fn create_a_black_knight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &KNIGHT, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    protection: ColorSet::of(Color::Black),
    abilities: &[
        flanking::TRIGGER,
        suspend::ability(mana("{1}{W}{W}"), "Suspend 3\u{2014}{1}{W}{W}"),
        triggered(
            triggers::LAST_TIME_COUNTER_REMOVED_FROM_THIS_IN_EXILE,
            create_a_black_knight,
            "When the last time counter is removed from this card while it's exiled, create a 2/2 black Knight creature token with flanking, protection from white, and haste.",
        ),
    ],
    suspend: Some(SuspendDef { count: 3, cost: mana("{1}{W}{W}") }),
    ..oracle::RIFTMARKED_KNIGHT
};

pub static EXTRA: &[&CardDef] = &[&KNIGHT];

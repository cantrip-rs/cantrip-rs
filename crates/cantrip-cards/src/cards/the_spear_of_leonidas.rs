use cantrip_api::*;
use cantrip_mechanics::attach::equip;
use cantrip_mechanics::{choose_from_hand, effects, tokens, triggers};
use cantrip_oracle as oracle;

/// Phobos, a legendary 3/2 red Horse creature token (CR 111.1, 111.4).
pub static PHOBOS: CardDef = CardDef {
    name: "Phobos",
    has_cost: false,
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Creature]),
    supertypes: Supertypes { basic: false, legendary: true, snow: false, world: false },
    subtypes: SubtypeSet::of(&[Subtype::Horse]),
    power: Some(3),
    toughness: Some(2),
    ..CardDef::BLANK
};

fn summon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &PHOBOS, 1)?;
    Ok(())
}

/// "Discard two cards, then draw two cards." (CR 701.9b, 121.1): all of a shorter hand, together, and two drawn whatever was
/// discarded (the ruling).
fn revelation(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let chosen = choose_from_hand(g, item.controller, item.object, 2)?;
    g.discard_together(&chosen);
    g.draw(item.controller, 2);
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(effects::subject_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::DoubleStrike]).0 }>, "Bull Rush \u{2014} It gains double strike until end of turn."),
    mode(summon, "Summon \u{2014} Create Phobos, a legendary 3/2 red Horse creature token."),
    mode(revelation, "Revelation \u{2014} Discard two cards, then draw two cards."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[
        modal_triggered(
            when(EventMask::ATTACKS, triggers::attached_creature_attacks_subject),
            &MODAL,
            "Whenever equipped creature attacks, choose one \u{2014} \u{2022} Bull Rush \u{2014} It gains double strike until end of turn. \u{2022} Summon \u{2014} Create Phobos, a legendary 3/2 red Horse creature token. \u{2022} Revelation \u{2014} Discard two cards, then draw two cards.",
        ),
        equip(mana("{2}"), "Equip {2}"),
    ],
    ..oracle::THE_SPEAR_OF_LEONIDAS
};

pub static EXTRA: &[&CardDef] = &[&PHOBOS];

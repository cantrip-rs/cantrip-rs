use cantrip_api::*;
use cantrip_mechanics::targets::filters;
use cantrip_mechanics::{graveyards, tokens};
use cantrip_oracle as oracle;

/// "Those creatures are Vampires in addition to their other types" (CR 205.1b, 611.2e): what each enters as, the word read
/// through the text (CR 612.2), for as long as it stays the object it is.
static AS_A_VAMPIRE_TOO: EntersAs = EntersAs { subtypes: &[Subtype::Vampire], ..EntersAs::NONE };

/// "Create a Blood token. If you sacrificed an Angel this way, create a number of Blood tokens equal to its toughness instead."
/// (CR 608.2h, 612.2): the creature the cost took, read as it last existed (the ruling).
fn create_blood(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let angel = g.words(item.object).subtype(Subtype::Angel);
    let count = match g.cost_objects(item).first().map(|&creature| g.chars(creature)) {
        Some(chars) if chars.has_subtype(angel) => chars.toughness.unwrap_or(0).max(0) as u32,
        _ => 1,
    };
    tokens::create(g, item.controller, &tokens::BLOOD, count)?;
    Ok(())
}

/// "A Blood token" (CR 111.10g, 205.3g): a token with the artifact type Blood.
fn blood_token(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    q.obj(id).token && q.chars(id).has_subtype(Subtype::Blood)
}

/// "Return each creature card from your graveyard to the battlefield with a finality counter on it." (CR 122.6, 614.1c,
/// 101.4): all at once, each entering with the counter.
fn return_your_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let cards: Vec<(ObjectId, PlayerId)> =
        graveyards::creature_cards_in_graveyards(g).filter(|&card| g.obj(card).owner == you).map(|card| (card, you)).collect();
    g.put_all_onto_battlefield_becoming(&cards, item, &AS_A_VAMPIRE_TOO, &[(CounterKind::Finality, 1)])?;
    Ok(())
}

/// Flying is a core keyword.
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            sacrifice(1, filters::another_creature),
            create_blood,
            "Sacrifice another creature: Create a Blood token. If you sacrificed an Angel this way, create a number of Blood tokens equal to its toughness instead.",
        ),
        ability(
            Cost::mana(mana("{W/B}{W/B}{W/B}")).and(sacrifice(6, blood_token)),
            return_your_creatures,
            "{W/B}{W/B}{W/B}, Sacrifice six Blood tokens: Return each creature card from your graveyard to the battlefield with a finality counter on it. Those creatures are Vampires in addition to their other types.",
        ),
    ],
    ..oracle::SHILGENGAR_SIRE_OF_FAMINE
};

pub static EXTRA: &[&CardDef] = &[&tokens::BLOOD];

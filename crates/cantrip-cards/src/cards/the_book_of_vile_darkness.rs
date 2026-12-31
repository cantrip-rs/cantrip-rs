use cantrip_api::*;
use cantrip_api::pay::{PayPart, PayParts};
use cantrip_api::select::{set_part, Choice, LargestFn, Part, SelectFn, Verdict};
use cantrip_mechanics::{select, tokens, triggers};
use cantrip_oracle as oracle;

/// Vecna, the legendary 8/8 black Zombie God creature token with indestructible The Book of Vile Darkness creates (CR 111.4),
/// before the triggered abilities of the exiled cards.
pub static VECNA: CardDef = CardDef {
    name: "Vecna",
    has_cost: false,
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    supertypes: Supertypes { basic: false, legendary: true, snow: false, world: false },
    subtypes: SubtypeSet::of(&[Subtype::Zombie, Subtype::God]),
    power: Some(8),
    toughness: Some(8),
    keywords: Keywords::of(&[Keyword::Indestructible]),
    text: "Indestructible",
    ..CardDef::BLANK
};

/// "If you lost 2 or more life this turn" (CR 603.4, 119.3).
fn you_lost_two_or_more_life(q: &dyn Query, asker: &Asker) -> bool {
    q.history().life_lost(asker.controller) >= 2
}

fn artifact_named(q: &dyn Query, id: ObjectId, name: &str) -> bool {
    let c = q.chars(id);
    c.is(CardType::Artifact) && c.name == name
}

fn eye_or_hand(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    id != asker.source && EYE_THEN_HAND.iter().any(|name| artifact_named(q, id, name))
}

const EYE_THEN_HAND: [&str; 2] = ["Eye of Vecna", "Hand of Vecna"];

fn eye_and_hand(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    select::one_card_to_a_slot(choice, 2, |id, half| artifact_named(q, id, EYE_THEN_HAND[half]))
}

fn largest_eye_and_hand(q: &dyn Query, choice: &Choice, _: u32) -> Vec<ObjectId> {
    select::largest_one_card_to_a_slot(choice, 2, |id, half| artifact_named(q, id, EYE_THEN_HAND[half]))
}

static EYE_AND_HAND: Part = set_part(&(eye_and_hand as SelectFn), &(largest_eye_and_hand as LargestFn), 0, "Eye of Vecna and Hand of Vecna");

/// "Artifacts you control named Eye of Vecna and Hand of Vecna" (CR 118.3, 201.2): two permanents, one of each name, exiled with
/// the Book in one action.
const EXILE_EYE_AND_HAND: Cost = Cost {
    parts: PayParts::of(PayPart { filter: Some(eye_or_hand), together: Some(&EYE_AND_HAND), ..PayPart::new(&pay::chosen::EXILE, 2) }),
    ..Cost::NONE
};

/// "Create Vecna, a legendary 8/8 black Zombie God creature token with indestructible and all triggered abilities of the exiled
/// cards." The exiled cards are The Book of Vile Darkness and the artifacts exiled with it to pay the cost, each read as the card
/// it is in exile, wherever that card is as this resolves; a token exiled is no card (CR 111.6). The abilities are part of the
/// text the token is created with, so a copy of it has them (CR 111.3, 707.2).
fn create_vecna(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let vecna = g.card_id(&VECNA);
    let mut values = g.token_copy(vecna, item.object).unwrap_or(Copiable::of(vecna));
    let paid = std::iter::once(item.object).chain(g.cost_objects(item).iter().copied());
    for exiled in paid.flat_map(|permanent| g.became_all(permanent)).filter(|&id| !g.obj(id).token) {
        let card = g.obj(exiled).card;
        for (index, ability) in g.card(card).abilities.iter().enumerate() {
            if matches!(ability, AbilityDef::Triggered(_)) {
                values = values.with_ability(AbilityRef { card, index: index as u8 });
            }
        }
    }
    g.create_token_copies_of(values, item.controller, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_END_STEP,
            tokens::create_zombies::<1>,
            "At the beginning of your end step, if you lost 2 or more life this turn, create a 2/2 black Zombie creature token.",
        )
        .condition(you_lost_two_or_more_life),
        ability(
            TAP.and(EXILE_THIS.along_with(EXILE_EYE_AND_HAND)),
            create_vecna,
            "{T}, Exile The Book of Vile Darkness and artifacts you control named Eye of Vecna and Hand of Vecna: Create Vecna, a legendary 8/8 black Zombie God creature token with indestructible and all triggered abilities of the exiled cards.",
        ),
    ],
    ..oracle::THE_BOOK_OF_VILE_DARKNESS
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE, &VECNA];

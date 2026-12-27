use cantrip_api::*;
use cantrip_mechanics::{library, pump, tokens, trample_until_end_of_turn};
use cantrip_oracle as oracle;

const NAME: &str = "Baru, Fist of Krosa";

/// "Whenever a Forest enters" (CR 603.6a, 305.6): a permanent with the Forest land type entering the battlefield under any player's
/// control. The type is read through Baru's own words (CR 612.2).
fn a_forest_enters(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. } if to.is(ZoneKind::Battlefield) && q.chars(*new).has_subtype(q.words(source).subtype(Subtype::Forest)) => {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Green creatures you control get +1/+1 and gain trample until end of turn" (CR 611.2c): the green creatures its controller controls
/// as this resolves, "green" read through Baru's own words (CR 612.2).
fn green_creatures_you_control_get_bigger_and_trample(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let green = g.words(item.object).color(Color::Green);
    let creatures: Vec<ObjectId> =
        g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature) && g.chars(id).colors.has(green)).collect();
    instruction(g, |g| {
        for &creature in &creatures {
            pump(g, item.object, creature, 1, 1);
            trample_until_end_of_turn(g, item.object, creature);
        }
    });
    Ok(())
}

/// "Discard another card named Baru, Fist of Krosa" (CR 701.9a): a card of the activator's hand with that name (CR 201.2a). Baru is on
/// the battlefield, so any such card is another.
fn card_named_baru(q: &dyn Query, _: &Asker, card: ObjectId) -> bool {
    library::object_names(q, card).contains(&NAME)
}

/// The green Wurm creature token grandeur makes (CR 111.4): 0/0 as the token is defined, its size given by `create_sized`.
pub static GREEN_WURM: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(0),
    ..token!(Wurm)
};

/// "Create an X/X green Wurm creature token, where X is the number of lands you control" (CR 111.1, 111.4): X is read as the ability
/// resolves, and the token is made at that size (`create_sized`), so a Wurm entering sees its size.
fn create_an_x_x_green_wurm(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = cantrip_mechanics::lands_you_control(g, item.controller) as i32;
    tokens::create_sized(g, item.object, item.controller, &GREEN_WURM, (x, x), 1)?;
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&GREEN_WURM];

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::ZONE_CHANGE, a_forest_enters),
            green_creatures_you_control_get_bigger_and_trample,
            "Whenever a Forest enters, green creatures you control get +1/+1 and gain trample until end of turn.",
        ),
        ability(
            discard(1, card_named_baru),
            create_an_x_x_green_wurm,
            "Grandeur \u{2014} Discard another card named Baru, Fist of Krosa: Create an X/X green Wurm creature token, where X is the number of lands you control.",
        ),
    ],
    ..oracle::BARU_FIST_OF_KROSA
};

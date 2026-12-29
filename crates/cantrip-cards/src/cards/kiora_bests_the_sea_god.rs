use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// The 8/8 blue Kraken creature token with hexproof (CR 111.4).
pub static KRAKEN: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Blue)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(8),
    toughness: Some(8),
    keywords: Keywords::of(&[Keyword::Hexproof]),
    text: "Hexproof",
    ..token!(Kraken)
};

/// "I \u{2014} Create an 8/8 blue Kraken creature token with hexproof."
fn create_kraken(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &KRAKEN, 1).map(|_| ())
}

/// "II \u{2014} Tap all nonland permanents target opponent controls. They don't untap during their controller's next untap
/// step." (CR 701.26a, 502.3): the target opponent's nonland permanents are tapped together and held.
fn tap_opponents_nonland_permanents(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let permanents: Vec<ObjectId> = g.permanents_of(opponent).into_iter().filter(|&id| !g.chars(id).is(CardType::Land)).collect();
    effects::tap_these_and_keep_them_tapped(g, item, &permanents);
    Ok(())
}

/// "III \u{2014} Gain control of target permanent an opponent controls. Untap it." (CR 613.1b, 701.26b)
fn gain_control_and_untap_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(object) = targets::object(g, item, 0) else { return Ok(()) };
    g.gain_control(item.object, object, item.controller, Duration::Indefinite);
    g.end_sentence();
    g.untap(object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, create_kraken, "I \u{2014} Create an 8/8 blue Kraken creature token with hexproof."),
        chapter(2, tap_opponents_nonland_permanents, "II \u{2014} Tap all nonland permanents target opponent controls. They don't untap during their controller's next untap step.")
            .targets(&[targets::OPPONENT]),
        chapter(3, gain_control_and_untap_target, "III \u{2014} Gain control of target permanent an opponent controls. Untap it.")
            .targets(&[targets::PERMANENT_AN_OPPONENT_CONTROLS]),
    ],
    ..oracle::KIORA_BESTS_THE_SEA_GOD
};

pub static EXTRA: &[&CardDef] = &[&KRAKEN];

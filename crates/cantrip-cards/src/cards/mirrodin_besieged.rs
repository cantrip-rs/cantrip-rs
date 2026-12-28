use cantrip_api::*;
use cantrip_mechanics::{choose, discard_chosen, targets, tokens, triggers};
use cantrip_oracle as oracle;

const MIRRAN: u8 = 0;
const PHYREXIAN: u8 = 1;

/// "As this enchantment enters, choose Mirran or Phyrexian" (CR 614.12a, 607.2f). With no choice made it has neither ability
/// (the ruling).
fn enters(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    choose::option_as_enters(g, entering, &CARD, 0..2)
}

/// "• Mirran — Whenever you cast an artifact spell" (CR 603.2), only while Mirran is the word chosen.
fn mirran_artifact_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    if choose::chosen_option(q, me, &CARD) != Some(MIRRAN) {
        return None;
    }
    triggers::artifact_spell_you_cast(q, me, event)
}

/// "Create a 1/1 colorless Myr artifact creature token." (CR 111.1)
fn create_a_myr(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::MYR, 1)?;
    Ok(())
}

/// "• Phyrexian — At the beginning of your end step" (CR 513.1), only while Phyrexian is the word chosen.
fn phyrexian_end_step(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    (choose::chosen_option(q, me, &CARD) == Some(PHYREXIAN)).then(|| triggers::your_end_step(q, me, event)).flatten()
}

/// "Draw a card, then discard a card. Then if there are fifteen or more artifact cards in your graveyard, target opponent loses
/// the game." (CR 608.2c, 104.3e): the graveyard is counted after the discard. With the opponent no longer a legal target the
/// ability doesn't resolve, so nothing is drawn either (CR 608.2b).
fn loot_and_maybe_win(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.draw(you, 1);
    discard_chosen(g, you, item.object, 1)?;
    g.end_sentence();
    let artifacts = g.graveyard_of(you).iter().filter(|&&id| g.chars(id).is(CardType::Artifact)).count();
    if artifacts >= 15
        && let Target::Player(opponent) = item.target(0)
    {
        g.lose_game(opponent);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters),
    labels: &["Mirran", "Phyrexian"],
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, mirran_artifact_spell),
            create_a_myr,
            "Mirran \u{2014} Whenever you cast an artifact spell, create a 1/1 colorless Myr artifact creature token.",
        ),
        triggered(
            when_asked(EventMask::STEP_BEGAN, phyrexian_end_step),
            loot_and_maybe_win,
            "Phyrexian \u{2014} At the beginning of your end step, draw a card, then discard a card. Then if there are fifteen or more artifact cards in your graveyard, target opponent loses the game.",
        )
        .targets(&[targets::OPPONENT]),
    ],
    ..oracle::MIRRODIN_BESIEGED
};

pub static EXTRA: &[&CardDef] = &[&tokens::MYR];

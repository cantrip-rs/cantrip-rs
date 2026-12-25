use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature is put into an opponent's graveyard from the battlefield" (CR 603.10a, 400.3): a permanent goes to its
/// owner's graveyard, so the opponent is its owner, whoever controlled it.
fn creature_put_into_an_opponents_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let old = triggers::dying(q, me.source, triggers::Which::A, event, |q, old| q.chars(old).is(CardType::Creature))?;
    if q.state().opponents(me.controller).any(|o| o == q.obj(old).owner) { Fired::about(Target::Object(old)) } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOUR_UPKEEP, effects::source_deals_one_to_controller, "At the beginning of your upkeep, this enchantment deals 1 damage to you."),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, creature_put_into_an_opponents_graveyard),
            effects::gain_life_equal_to_subject_toughness,
            "Whenever a creature is put into an opponent's graveyard from the battlefield, you gain life equal to its toughness.",
        ),
    ],
    ..oracle::GRIM_FEAST
};

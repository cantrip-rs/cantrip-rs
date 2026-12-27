use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::job_select::JOB_SELECT;
use cantrip_mechanics::tokens::HERO_1_1_COLORLESS;
use cantrip_mechanics::{copy, lands, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Instant or sorcery card from defending player's graveyard" (CR 115.1, 508.5): the defending player of the creature that
/// has the ability.
fn instant_or_sorcery_in_defending_players_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_defending_players_graveyard(q, asker, t)
        && matches!(t, Target::Object(id) if q.chars(id).is(CardType::Instant) || q.chars(id).is(CardType::Sorcery))
}

/// The granted "exile up to one target instant or sorcery card from defending player's graveyard. If you do, copy it. You may
/// cast the copy by paying {3} rather than paying its mana cost." (CR 118.9, 608.2g, 707.12): "if you do" is the card having
/// gone to exile. The copy is cast as this resolves or not at all.
fn exile_it_and_may_cast_a_copy_for_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let exiled = g.exile(card);
    if g.obj(exiled).zone.is(ZoneKind::Exile) {
        copy::may_cast_a_copy_for(g, item.controller, exiled, mana("{3}"))?;
    }
    Ok(())
}

/// "Spirit of the Whalaqee \u{2014} Equip {2}" is equip with a flavor word (CR 207.2d, 702.6a).
pub static CARD: CardDef = CardDef {
    abilities: &[JOB_SELECT, equip(mana("{2}"), "Spirit of the Whalaqee \u{2014} Equip {2}")],
    delayed: &[triggered(
        triggers::THIS_ATTACKS,
        exile_it_and_may_cast_a_copy_for_three,
        "Whenever this creature attacks, exile up to one target instant or sorcery card from defending player's graveyard. If you do, copy it. You may cast the copy by paying {3} rather than paying its mana cost.",
    )
    .targets(&[up_to_one(instant_or_sorcery_in_defending_players_graveyard)])],
    statics: &[
        static_ability(Layer::Type, attached_object, statics::also_a::<{ lands::sub(Subtype::Wizard) }>, "Equipped creature is a Wizard in addition to its other types."),
        static_ability(Layer::Ability, attached_object, statics::grant_delayed_ability, "Equipped creature has \"Whenever this creature attacks, exile up to one target instant or sorcery card from defending player's graveyard. If you do, copy it. You may cast the copy by paying {3} rather than paying its mana cost.\"").continues(),
        static_ability(Layer::PtModify, attached_object, statics::plus_pt::<0, 2>, "Equipped creature gets +0/+2.").continues(),
    ],
    ..oracle::BLUE_MAGES_CANE
};

pub static EXTRA: &[&CardDef] = &[&HERO_1_1_COLORLESS];

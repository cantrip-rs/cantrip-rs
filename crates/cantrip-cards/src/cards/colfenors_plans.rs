use cantrip_api::*;
use cantrip_mechanics::{top_of_library, triggers};
use cantrip_oracle as oracle;

/// "When this enchantment enters, exile the top seven cards of your library face down." They are exiled with this enchantment
/// (CR 607.2a), whose controller may look at them. A shorter library gives what it has (CR 609.3).
fn exile_seven_face_down(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = top_of_library(g, item.controller, 7);
    let exiled = g.exile_face_down(&cards, Some(g.linked(item)));
    g.controller_may_look(&exiled);
    Ok(())
}

/// "You may play lands and cast spells from among those cards": the controller of this enchantment, any card exiled with it,
/// while it is on the battlefield.
fn allows(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> bool {
    player == asker.controller && q.exiled_with(q.linked_to(asker)).contains(&card)
}

/// "Skip your draw step." (CR 614.10): this enchantment's controller only.
fn skip_draw(_: &dyn Query, asker: &Asker, player: PlayerId) -> bool {
    player == asker.controller
}

/// "You can't cast more than one spell each turn." (CR 101.2): every spell its controller cast this turn counts, this
/// enchantment itself included (the ruling), but not the spell being asked about.
fn one_spell_each_turn(q: &dyn Query, asker: &Asker, player: PlayerId, spell: ObjectId) -> bool {
    player != asker.controller || !q.history().casts_by(player).any(|cast| cast.spell != spell)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        exile_seven_face_down,
        "When this enchantment enters, exile the top seven cards of your library face down.",
    )],
    exile_casts: &[ExileCast {
        text: "You may look at the cards exiled with this enchantment, and you may play lands and cast spells from among those cards.",
        from: ZoneKind::Exile,
        allows,
        additional: Cost::NONE,
        any_type: false,
        any_color: false,
        lands: true,
        life_for_mana_value: false,
        instead: None,
        spell_replacement: None,
    }],
    skip_steps: &[SkipStep { applies: skip_draw, step: Step::Draw }],
    spell_rules: &[one_spell_each_turn],
    ..oracle::COLFENORS_PLANS
};

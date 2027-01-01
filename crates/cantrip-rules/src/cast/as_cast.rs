//! A card read as the spell it would be (CR 601.2a, 601.3e): the face it is cast as, its characteristics on the stack, and the
//! views of the game (`Query`) in which it already is that spell.

use cantrip_api::*;

use crate::{Cx, ops, static_rules};
use crate::actions::sorcery_timing;
use crate::activate::activated;
use crate::cast::announce::{least_x, x_bound};
use crate::cast::cost::{cast_parts_by, granted_way_cost};
use crate::layers;
use crate::permissions::{
    flash_permissions, Given, has_granted_way_as_cast, MOST_MANA_VALUE_TRIED, way_changes_spell, way_of_spell,
};
use crate::pay::offer::spell_measured_most;
use crate::cast::payable::offer_begun;
use crate::targets::targets_with_way;

/// The face of `card` a cast by the way `way` casts, as `ops::as_cast` names it: `None` for the card itself (CR 709.3,
/// 716.3, 721.3, 712.6a, 702.103b).
pub(super) fn cast_face_id(cx: &Cx, card: ObjectId, way: u8) -> Option<CardId> {
    let whole = cx.card(cx.s().obj(card).card);
    let face = cast_face(whole, way);
    (!std::ptr::eq(face, whole)).then(|| cx.card_id(face))
}

/// The characteristics `card` cast by `player` its way `way` would have as the spell on the stack (CR 601.3e, `ops::as_cast`):
/// the face that way casts, with every continuous effect that would apply to it there (`Game::chars_as_cast`).
pub(crate) fn spell_chars_as_cast(cx: &mut Cx, card: ObjectId, way: u8, player: PlayerId) -> Chars {
    let face = cast_face_id(cx, card, way);
    ops::as_cast(cx, card, face, None, player, |cx| cx.chars(card))
}

/// What the offer of `priority_options` asks of the spells the cards `player` could cast would be (CR 601.2a, 601.3e): a
/// spell is put on the stack before anything about it is announced, as the face it is cast as alone, under its caster, and a
/// permission, an alternative cost or a cost change that reads it reads that spell - with the effects that apply to it there,
/// not the card where it is. Open only for the length of that question (`Game::spells_as_cast`), closed at any other time; no
/// part of the position.
///
/// The card where it is has the face's own values (`layers::chars_as_face`) and the same effects as the spell would, unless
/// a static ability that functions outside the battlefield exists (`layers::statics_everywhere`: Arcane Adaptation's
/// "creature spells you control" reads the controller and the zone), or the card has a characteristic-defining ability of
/// its own, which could read its zone or controller (CR 604.3), or the cast judged is by a way that gives the spell layer
/// effects as it is cast (`way`, `GrantedWay::spell_effects`: The Tomb of Aclazotz's "is a Vampire"; `GrantedWay::gains`), or
/// a permanent gives spells abilities as they are cast (`CardDef::spell_gains`, CR 610.5): only then is anything put on the
/// stack for the moment (`ops::as_cast`), and only for the card, face and way the offer asks about, once each. An answer
/// not yet judged is taken as the card where it is, and the question is asked again once it is judged, if it turns out
/// otherwise (`judge_spells_as_cast`).
///
/// The ability given to the card by which it would be cast (CR 400.7g) is the one thing known of the spell with nothing put on
/// the stack: what is asked while the casts of a card are judged (`casting`) is answered of them (`has_granted_way_as_cast`).
#[derive(Default)]
pub(crate) struct SpellsAsCast {
    pub(crate) open: bool,
    pub(crate) player: PlayerId,
    /// A static ability that functions outside the battlefield exists, or one that gives spells abilities as they are cast
    /// (`spells_changed`).
    everywhere: bool,
    /// The first of those exists: a card may have or have lost flash where it is (`permissions::has_flash`).
    pub(crate) outside: bool,
    /// The card whose casts are being judged now, and the way they are by where the spell has something of it (`way_of_spell`),
    /// for the length of `judging_cast`: what is asked of that card then is asked of the spell it would be
    /// (`has_granted_way_as_cast`). Set as well while an effect that resolves has a card cast, with the offer closed.
    pub(crate) casting: Option<ObjectId>,
    pub(crate) way: Option<Grant>,
    /// The question is asked with sorcery timing (CR 307.5): whether a cast is as though it had flash changes only which
    /// pass of the offer makes it, so it is not judged.
    sorcery: bool,
    /// Whether an effect lets the player cast some spells as though they had flash (`static_rules::flash_effects`), and the
    /// permanents whose static abilities may let them (`static_rules::flash_granters`).
    flash_effects: bool,
    granters: Vec<crate::static_rules::RuleText>,
    /// Each card and face (`None`: the card itself) judged: whether a permission lets it be cast as though it had flash, and
    /// the characteristics of the spell, where they are not those of the card where it is.
    flash: Vec<(SpellFace, bool)>,
    chars: Vec<(SpellFace, Option<Chars>)>,
    /// Those the offer asked about that are not judged yet.
    asked_flash: Vec<SpellFace>,
    asked_chars: Vec<SpellFace>,
}

/// A card, the face it would be cast as (`None`: the card itself) and the way it would be cast by where the spell has
/// something of it (`SpellsAsCast::way`), as `SpellsAsCast` keeps what it judges of them.
type SpellFace = (ObjectId, Option<CardId>, Option<Grant>);

impl SpellsAsCast {
    pub(crate) fn open(cx: &Cx, player: PlayerId) -> SpellsAsCast {
        let outside = layers::statics_everywhere(cx.cards(), cx.s());
        SpellsAsCast {
            open: true,
            player,
            everywhere: outside || spells_given_abilities(cx),
            outside,
            sorcery: sorcery_timing(cx, player),
            flash_effects: static_rules::flash_effects(cx, player).next().is_some(),
            granters: static_rules::flash_granters(cx),
            ..SpellsAsCast::default()
        }
    }

    /// Whether the spell `card` would be may differ from the card where it is: see the type. The ability the way itself is
    /// (CR 400.7g) is none of its characteristics the layers give: `has_granted_way_as_cast` says it.
    fn judged(&self, cx: &Cx, card: ObjectId) -> bool {
        self.everywhere || self.way.is_some_and(|g| way_changes_spell(cx, cx.cards(), g, self.player)) || own_characteristic_defining(cx, card)
    }
}

/// Whether something on the battlefield could make a spell other than its card is where it is: a static ability that functions
/// outside the battlefield (`layers::statics_everywhere`), or one that gives spells abilities as they are cast
/// (`CardDef::spell_gains`, CR 610.5) - or a resolved effect that does (`EffectKind::SpellGain`, CR 611.2f).
pub(crate) fn spells_changed(cx: &Cx) -> bool {
    layers::statics_everywhere(cx.cards(), cx.s()) || spells_given_abilities(cx)
}

/// The second half of `spells_changed`: something gives spells abilities as they are cast.
fn spells_given_abilities(cx: &Cx) -> bool {
    static_rules::spell_gainers(cx).next().is_some()
        || cx.s().effects.iter().any(|e| matches!(e.kind, EffectKind::SpellGain { .. }))
}

/// Whether `card`'s card has a characteristic-defining ability (CR 604.3), which functions in every zone and could read the
/// zone or controller of its object.
fn own_characteristic_defining(cx: &Cx, card: ObjectId) -> bool {
    cx.cards().texts(cx.s(), cx.s().obj(card)).any(|c| cx.card(c).statics.iter().any(|st| st.own))
}

/// Whether `card`'s own static ability could give it flash as a spell (CR 113.6e, 601.3d: Colossal Rattlewurm's "has flash as long
/// as you control a Desert", an ability that functions on the stack).
fn may_give_itself_flash(cx: &Cx, card: ObjectId) -> bool {
    cx.cards().texts(cx.s(), cx.s().obj(card)).any(|c| cx.card(c).statics.iter().any(|st| st.own && st.layer == Layer::Ability))
}

/// Whether a permission lets the player `priority_options` asks for cast `card` as `face` (`None`: itself) as though it had
/// flash (CR 307.5, 601.3b, 702.8a): an effect's for some card types (Teferi, Time Raveler's "sorcery spells"), a static
/// ability's for some spells (Rattlechains's "Spirit spells", Sigarda's Aid's "Aura and Equipment spells"), or the rules', for a
/// spell its own ability gives flash while a condition holds (CR 601.3d, `may_give_itself_flash`), judged on the spell
/// it would be (`SpellsAsCast`). Not yet judged, it is taken as not, and the offer asks for it to be (`ask_as_though_flash`).
pub(crate) fn as_though_flash(cx: &Cx, card: ObjectId, face: Option<CardId>) -> bool {
    as_though_flash_judged(cx, card, face).unwrap_or_else(|| {
        ask_as_though_flash(cx, card, face);
        false
    })
}

/// `as_though_flash`, or `None` where it is not yet judged on the spell the card would be.
pub(crate) fn as_though_flash_judged(cx: &Cx, card: ObjectId, face: Option<CardId>) -> Option<bool> {
    let t = cx.g.spells_as_cast.borrow();
    let key = (card, face, t.way);
    if !t.open || (t.granters.is_empty() && !t.flash_effects && !may_give_itself_flash(cx, card)) {
        return Some(false);
    }
    if !t.judged(cx, card) {
        let view = face.map(|face| AsFace { cx, spell: card, face });
        let q: &dyn Query = match &view {
            Some(view) => view,
            None => cx,
        };
        return Some(!flash_permissions(cx, q, &t.granters, t.player, card).is_empty());
    }
    if t.sorcery {
        return Some(false);
    }
    t.flash.iter().find(|(k, _)| *k == key).map(|&(_, granted)| granted)
}

/// Asks for `as_though_flash` of `card` cast as `face` to be judged on the spell it would be (`judge_spells_as_cast`).
pub(crate) fn ask_as_though_flash(cx: &Cx, card: ObjectId, face: Option<CardId>) {
    let mut t = cx.g.spells_as_cast.borrow_mut();
    let key = (card, face, t.way);
    if !t.asked_flash.contains(&key) {
        t.asked_flash.push(key);
    }
}

/// The characteristics `card` cast as `face` (`None`: itself) would have as the spell on the stack under the player
/// `priority_options` asks for, where they are not those of the card where it is (`SpellsAsCast`): what an alternative cost's
/// or a cost change's rule reads of the spell.
pub(crate) fn spell_chars(cx: &Cx, card: ObjectId, face: Option<CardId>) -> Option<Chars> {
    let key = {
        let t = cx.g.spells_as_cast.borrow();
        if !t.open || !t.judged(cx, card) {
            return None;
        }
        let key = (card, face, t.way);
        if let Some(&(_, chars)) = t.chars.iter().find(|(k, _)| *k == key) {
            return chars;
        }
        if t.asked_chars.contains(&key) {
            return None;
        }
        key
    };
    cx.g.spells_as_cast.borrow_mut().asked_chars.push(key);
    None
}

/// The characteristics `card` cast by `player` as `face` (`None`: itself), by the way `by`, would have as the spell on the stack
/// (`ops::as_cast`), and the permissions that let it be cast as though it had flash (`flash_permissions`), one of the `granters`'
/// or an effect's: those that hold of the spell there, and those that hold of it where the card still is. A permission for the
/// spells cast some way ("you may cast noncreature spells from the top of your library. If you cast a spell this way, you may cast
/// it as though it had flash", Elsha of the Infinite; Azula, Cunning Usurper's of the cards exiled with her) is about where the
/// card is cast from, which is judged before it moves (CR 601.3).
pub(crate) fn flash_permissions_as_cast(
    cx: &mut Cx,
    granters: &[static_rules::RuleText],
    player: PlayerId,
    card: ObjectId,
    face: Option<CardId>,
    by: Option<Grant>,
) -> (Chars, Vec<ObjectId>) {
    let (chars, mut sources) = ops::as_cast(cx, card, face, by, player, |cx| (cx.chars(card), flash_permissions(cx, cx, granters, player, card)));
    let here = AsSpell { q: &*cx, spell: card, chars };
    for source in flash_permissions(cx, &here, granters, player, card) {
        if !sources.contains(&source) {
            sources.push(source);
        }
    }
    (chars, sources)
}

/// Judges what the offer asked of the spells the cards would be and had not judged (`SpellsAsCast`), each with the card put
/// on the stack for the moment as that spell (`ops::as_cast`). Whether any answer differs from the one the offer took for
/// granted, so that it must be made again.
pub(crate) fn judge_spells_as_cast(cx: &mut Cx) -> bool {
    let (player, granters, asked_flash, asked_chars) = {
        let mut t = cx.g.spells_as_cast.borrow_mut();
        (t.player, t.granters.clone(), std::mem::take(&mut t.asked_flash), std::mem::take(&mut t.asked_chars))
    };
    let mut changed = false;
    for (card, face, way) in asked_flash {
        let (spell, sources) = flash_permissions_as_cast(cx, &granters, player, card, face, way);
        // CR 601.3d. Flash that another object gives the card, or the card has whatever happens, is asked of the card where it is
        // (`permissions::has_flash`).
        let granted = !sources.is_empty() || (spell.has(Keyword::Flash) && may_give_itself_flash(cx, card));
        changed |= granted;
        cx.g.spells_as_cast.borrow_mut().flash.push(((card, face, way), granted));
    }
    for (card, face, way) in asked_chars {
        let differs = chars_as_cast(cx, card, face, way, player);
        changed |= differs.is_some();
        cx.g.spells_as_cast.borrow_mut().chars.push(((card, face, way), differs));
    }
    changed
}

/// `chars_as_cast` where it could be other than the card where it is (`SpellsAsCast`), for a cast an effect makes as it
/// resolves (by no way a permanent or an effect gives).
pub(super) fn chars_as_cast_now(cx: &mut Cx, card: ObjectId, face: Option<CardId>, player: PlayerId) -> Option<Chars> {
    if !spells_changed(cx) && !own_characteristic_defining(cx, card) {
        return None;
    }
    chars_as_cast(cx, card, face, None, player)
}

/// The characteristics `card` cast by `player` as `face` (`None`: itself), by the way `by`, would have as the spell on the
/// stack (`ops::as_cast`), where they are not those of the card where it is, judged as that face: what an alternative cost or
/// a cost change reads.
fn chars_as_cast(cx: &mut Cx, card: ObjectId, face: Option<CardId>, by: Option<Grant>, player: PlayerId) -> Option<Chars> {
    let here = {
        let _face_up = layers::judged_face_up(cx.s(), card);
        match face {
            Some(face) => layers::chars_as_face(cx.cards(), cx.s(), &cx.g.log, card, face),
            None => cx.chars(card),
        }
    };
    let mut there = ops::as_cast(cx, card, face, by, player, |cx| cx.chars(card));
    // A spell is one (CR 112.1), which the card where it is was not: no alternative cost's or cost change's rule asks.
    there.spell = here.spell;
    (there != here).then_some(there)
}

/// Any query, with the spell a card would be read as `chars` (`spell_chars`): an alternative cost's or a cost change's rule
/// asks its characteristics of the spell, and everything else of the card where it is (Omniscience's "from your hand").
/// So too a creature that blocks as though it had reach, for the blocking rules (CR 609.4, `turn::can_block`).
pub(crate) struct AsSpell<'a> {
    pub(crate) q: &'a dyn Query,
    pub(crate) spell: ObjectId,
    pub(crate) chars: Chars,
}

impl Query for AsSpell<'_> {
    fn words(&self, id: ObjectId) -> Words {
        if id == self.spell { cantrip_api::words(self.card_table(), self.state(), id) } else { self.q.words(id) }
    }

    fn others_text(&self) -> OthersText<'_> {
        self.q.others_text()
    }

    fn can_attach_to(&self, attachment: ObjectId, host: ObjectId) -> bool {
        crate::attach::host_allows(self, attachment, host, true)
    }

    fn enchanting_forbidden(&self, host: ObjectId, aura: ObjectId, attaching: bool) -> bool {
        self.q.enchanting_forbidden(host, aura, attaching)
    }

    fn ability_giver(&self, asker: &Asker) -> Option<ObjectId> {
        self.q.ability_giver(asker)
    }

    fn can_untap(&self, permanent: ObjectId) -> bool {
        self.q.can_untap(permanent)
    }

    fn can_gain_life(&self, player: PlayerId) -> bool {
        self.q.can_gain_life(player)
    }

    fn goaders(&self, creature: ObjectId) -> Vec<PlayerId> {
        self.q.goaders(creature)
    }

    fn colorless_as_damage_source(&self, source: ObjectId, colors: ColorSet) -> bool {
        self.q.colorless_as_damage_source(source, colors)
    }

    fn has_granted_way(&self, card: ObjectId) -> bool {
        self.q.has_granted_way(card)
    }

    fn has_madness(&self, card: ObjectId) -> bool {
        self.q.has_madness(card)
    }

    fn has_given_flashback(&self, card: ObjectId) -> bool {
        self.q.has_given_flashback(card)
    }

    fn casting_for(&self, spell: ObjectId, kind: WayKind) -> bool {
        self.q.casting_for(spell, kind)
    }

    fn mana_could_pay(&self, mana: &[(Mana, u32, bool)], at_most: u32, cost: &ManaCost) -> bool {
        crate::mana::search::mana_could_pay(mana, at_most, cost)
    }

    fn producible_types(&self, permanent: ObjectId) -> (ColorSet, bool) {
        self.q.producible_types(permanent)
    }

    fn seen_by_all(&self, id: ObjectId) -> bool {
        self.q.seen_by_all(id)
    }

    fn speculate_resolution(&self, item: Target, settled: &dyn Fn(&cantrip_api::Speculated<'_>) -> bool, visit: &mut dyn FnMut(&cantrip_api::Speculated<'_>) -> std::ops::ControlFlow<()>) -> cantrip_api::Speculation<()> {
        self.q.speculate_resolution(item, settled, visit)
    }

    fn linked_card(&self, card: CardId) -> CardId {
        self.q.linked_card(card)
    }

    fn names_its_source(&self, waiting: Waiting) -> bool {
        self.q.names_its_source(waiting)
    }

    fn text_linked(&self, source: ObjectId) -> Linked {
        self.q.text_linked(source)
    }

    fn state(&self) -> &GameState {
        self.q.state()
    }

    fn instructing(&self) -> Option<&StackItem> {
        self.q.instructing()
    }

    fn activation_under_way(&self) -> Option<ActivationUnderWay> {
        self.q.activation_under_way()
    }

    fn is_being_declared_as_attacker(&self, id: ObjectId) -> bool {
        self.q.is_being_declared_as_attacker(id)
    }

    fn effect_controller(&self) -> Option<PlayerId> {
        self.q.effect_controller()
    }

    fn card(&self, id: CardId) -> &'static CardDef {
        self.q.card(id)
    }

    fn card_table(&self) -> &CardTable {
        self.q.card_table()
    }

    fn chars(&self, id: ObjectId) -> Chars {
        if id == self.spell { self.chars } else { self.q.chars(id) }
    }

    /// Its mana cost is the face's, as the card where it is has it (CR 202.3).
    fn mana_value(&self, id: ObjectId) -> u32 {
        self.q.mana_value(id)
    }

    fn token_chars(&self, card: CardId, copy: Option<Copiable>) -> Chars {
        self.q.token_chars(card, copy)
    }

    fn copiable_colors(&self, id: ObjectId) -> ColorSet {
        self.q.copiable_colors(id)
    }

    fn card_id(&self, def: &'static CardDef) -> CardId {
        self.q.card_id(def)
    }

    fn lost_all_abilities(&self, id: ObjectId) -> bool {
        self.q.lost_all_abilities(id)
    }

    fn events(&self) -> &[Record] {
        self.q.events()
    }

    fn can_target(&self, asker: &Asker, target: Target) -> bool {
        self.q.can_target(asker, target)
    }

    fn things_it_could_target(&self, of: Target) -> Vec<Target> {
        self.q.things_it_could_target(of)
    }
}

/// Any query, with `source`'s text read through `words`: those a resolved spell or ability's effect was made with (CR 612.1,
/// 608.2h), which a text-changing effect on the source since has not changed (`EffectKind::SpellAlternative`'s).
pub(crate) struct WithWords<'a> {
    pub(crate) q: &'a dyn Query,
    pub(crate) source: ObjectId,
    pub(crate) words: Words,
    /// For a lasting redirection effect's functions, the recipient it names (`EffectKind::Replacement`'s `into`, CR 614.9):
    /// what `Query::redirected_to` answers. `Target::None` otherwise.
    pub(crate) into: Target,
    /// For a lasting replacement effect's functions, the number it fixed as it was made (`EffectKind::Replacement`'s
    /// `value`, CR 608.2h): what `Query::replacement_value` answers. 0 otherwise.
    pub(crate) value: u32,
    /// For a lasting replacement rule's functions, the player it names (`EffectKind::ReplacementRule`'s `player`): what
    /// `Query::replacement_player` answers. `None` otherwise.
    pub(crate) player: Option<PlayerId>,
}

impl<'a> WithWords<'a> {
    /// `q` read as the lasting effect `e`'s functions read it: its source's text through the words it was made with, and
    /// the recipient a redirection effect names and the number it fixed (`EffectKind::Replacement`'s `into` and `value`),
    /// or the number a resolved rule's words fixed (`EffectKind::LastingRule`'s `value`).
    pub(crate) fn effect(q: &'a dyn Query, e: &ContinuousEffect) -> WithWords<'a> {
        let into = match e.kind {
            EffectKind::Replacement { into, .. } => into,
            _ => Target::None,
        };
        WithWords { q, source: e.source, words: e.words, into, value: e.kind.replacement_value(), player: e.kind.replacement_player() }
    }
}

impl Query for WithWords<'_> {
    fn redirected_to(&self) -> Target {
        self.into
    }

    fn replacement_value(&self) -> u32 {
        self.value
    }

    fn replacement_player(&self) -> Option<PlayerId> {
        self.player
    }

    fn can_attach_to(&self, attachment: ObjectId, host: ObjectId) -> bool {
        self.q.can_attach_to(attachment, host)
    }

    fn enchanting_forbidden(&self, host: ObjectId, aura: ObjectId, attaching: bool) -> bool {
        self.q.enchanting_forbidden(host, aura, attaching)
    }

    fn ability_giver(&self, asker: &Asker) -> Option<ObjectId> {
        self.q.ability_giver(asker)
    }

    fn can_untap(&self, permanent: ObjectId) -> bool {
        self.q.can_untap(permanent)
    }

    fn can_gain_life(&self, player: PlayerId) -> bool {
        self.q.can_gain_life(player)
    }

    fn goaders(&self, creature: ObjectId) -> Vec<PlayerId> {
        self.q.goaders(creature)
    }

    fn colorless_as_damage_source(&self, source: ObjectId, colors: ColorSet) -> bool {
        self.q.colorless_as_damage_source(source, colors)
    }

    fn has_granted_way(&self, card: ObjectId) -> bool {
        self.q.has_granted_way(card)
    }

    fn has_madness(&self, card: ObjectId) -> bool {
        self.q.has_madness(card)
    }

    fn has_given_flashback(&self, card: ObjectId) -> bool {
        self.q.has_given_flashback(card)
    }

    fn casting_for(&self, spell: ObjectId, kind: WayKind) -> bool {
        self.q.casting_for(spell, kind)
    }

    fn mana_could_pay(&self, mana: &[(Mana, u32, bool)], at_most: u32, cost: &ManaCost) -> bool {
        crate::mana::search::mana_could_pay(mana, at_most, cost)
    }

    fn producible_types(&self, permanent: ObjectId) -> (ColorSet, bool) {
        self.q.producible_types(permanent)
    }

    fn seen_by_all(&self, id: ObjectId) -> bool {
        self.q.seen_by_all(id)
    }

    fn speculate_resolution(&self, item: Target, settled: &dyn Fn(&cantrip_api::Speculated<'_>) -> bool, visit: &mut dyn FnMut(&cantrip_api::Speculated<'_>) -> std::ops::ControlFlow<()>) -> cantrip_api::Speculation<()> {
        self.q.speculate_resolution(item, settled, visit)
    }

    fn words(&self, id: ObjectId) -> Words {
        if id == self.source { self.words } else { self.q.words(id) }
    }

    fn others_text(&self) -> OthersText<'_> {
        self.q.others_text()
    }

    fn linked_card(&self, card: CardId) -> CardId {
        self.q.linked_card(card)
    }

    fn names_its_source(&self, waiting: Waiting) -> bool {
        self.q.names_its_source(waiting)
    }

    fn text_linked(&self, source: ObjectId) -> Linked {
        self.q.text_linked(source)
    }

    fn state(&self) -> &GameState {
        self.q.state()
    }

    fn instructing(&self) -> Option<&StackItem> {
        self.q.instructing()
    }

    fn activation_under_way(&self) -> Option<ActivationUnderWay> {
        self.q.activation_under_way()
    }

    fn is_being_declared_as_attacker(&self, id: ObjectId) -> bool {
        self.q.is_being_declared_as_attacker(id)
    }

    fn effect_controller(&self) -> Option<PlayerId> {
        self.q.effect_controller()
    }

    fn card(&self, id: CardId) -> &'static CardDef {
        self.q.card(id)
    }

    fn card_table(&self) -> &CardTable {
        self.q.card_table()
    }

    fn chars(&self, id: ObjectId) -> Chars {
        self.q.chars(id)
    }

    fn mana_value(&self, id: ObjectId) -> u32 {
        self.q.mana_value(id)
    }

    fn token_chars(&self, card: CardId, copy: Option<Copiable>) -> Chars {
        self.q.token_chars(card, copy)
    }

    fn copiable_colors(&self, id: ObjectId) -> ColorSet {
        self.q.copiable_colors(id)
    }

    fn card_id(&self, def: &'static CardDef) -> CardId {
        self.q.card_id(def)
    }

    fn lost_all_abilities(&self, id: ObjectId) -> bool {
        self.q.lost_all_abilities(id)
    }

    fn events(&self) -> &[Record] {
        self.q.events()
    }

    fn can_target(&self, asker: &Asker, target: Target) -> bool {
        self.q.can_target(asker, target)
    }

    fn things_it_could_target(&self, of: Target) -> Vec<Target> {
        self.q.things_it_could_target(of)
    }
}

/// The casts among `options`, and the suspends among them (CR 702.62a: "any time you could begin to cast this card"), that a
/// static ability forbids for the qualities of the spell each would cast (CR 101.2, 601.3: Gaddock Teeg, Deafening Silence), or
/// the rule of the game does (CR 205.4e: a legendary instant or sorcery, while its caster controls no legendary creature or
/// planeswalker), judged on that spell on the stack under its caster, the face it is cast as alone (CR 601.2a, 601.3e, 709.3a, 716.3a,
/// 712.6a, `ops::as_cast`): what an effect makes it there as their spell (Arcane Adaptation's "creature spells you control")
/// is what the ban reads. A cast whose way announces an X (`announced_x_of`) is begun where some X lifts the ban (CR
/// 601.3a); suspend casts the card without paying its mana cost, X 0 (CR 702.62a, 107.3b). Judged only where such a ban
/// exists, each face once for each.
pub(crate) fn casts_forbidden_on_the_stack(cx: &mut Cx, player: PlayerId, options: &mut Vec<ActionOption>) {
    // Nothing to judge where nothing is cast and no card's ability is activated from outside the battlefield (suspend).
    let away = |o: &ActionOption| o.source.is_some_and(|card| !cx.s().obj(card).zone.is(ZoneKind::Battlefield));
    if !options.iter().any(|o| o.kind == ActionKind::CastSpell || (o.kind == ActionKind::ActivateAbility && away(o))) {
        return;
    }
    let forbidders = static_rules::spell_bans(cx, player);
    if forbidders.is_empty() {
        return;
    }
    let mut judged: Vec<((SpellFace, AnnouncedX), bool)> = Vec::new();
    let mut kept = Vec::with_capacity(options.len());
    for o in std::mem::take(options) {
        let cast = match (o.kind, o.source) {
            (ActionKind::CastSpell, Some(card)) => Some((
                (card, cast_face_id(cx, card, o.index), way_of_spell(cx, cx.cards(), o.granted_by, player)),
                announced_x_of(cx, player, &o, card),
            )),
            (ActionKind::ActivateAbility, Some(card)) if suspends(cx, card, o.index) => Some(((card, None, None), AnnouncedX::NONE)),
            _ => None,
        };
        if let Some(key) = cast {
            let forbidden = match judged.iter().find(|(k, _)| *k == key) {
                Some(&(_, forbidden)) => forbidden,
                None => {
                    let ((card, face, by), x) = key;
                    let forbidden = forbidden_as_cast(cx, &forbidders, card, face, by, player, x);
                    judged.push((key, forbidden));
                    forbidden
                }
            };
            if forbidden {
                continue;
            }
        }
        kept.push(o);
    }
    *options = kept;
}

/// Whether the activated ability `index` of `card` is one that may be activated only when the card could be cast (suspend,
/// CR 702.62a: `Timing::AsCast`), from a zone that is not the battlefield.
fn suspends(cx: &Cx, card: ObjectId, index: u8) -> bool {
    !cx.s().obj(card).zone.is(ZoneKind::Battlefield)
        && cx.chars(card).abilities().nth(index as usize).and_then(|ability| activated(cx, ability)).is_some_and(|def| def.timing == Timing::AsCast)
}

/// What an X the cast of a spell announces is as far as (CR 107.3a, 601.2b), whose mana value it may change (CR 202.3e).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct AnnouncedX {
    /// It is paid in mana, so as far as the mana there could be pays (`x_bound`).
    pub(super) mana: bool,
    /// It measures what an alternative cost takes, so as far as what could pay that (`spell_measured_most`): "exile a blue
    /// card with mana value X from your hand rather than pay this spell's mana cost" (Disrupting Shoal).
    pub(super) measured: u32,
}

impl AnnouncedX {
    /// No X to announce: it is 0 (CR 107.3b).
    pub(super) const NONE: AnnouncedX = AnnouncedX { mana: false, measured: 0 };
}

/// Whether `bans` (`static_rules::spell_bans`, made for `player`) forbid `player` to cast `card` as `face` (`None`: the card
/// itself), judged on the spell it would be on the stack under them (CR 101.2, 601.3, 601.3e, `ops::as_cast`). Where only
/// CR 205.4e could forbid it and the spell could be nothing but the face where the card is (`SpellsAsCast`: no static
/// ability that functions outside the battlefield, no characteristic-defining ability of its own, no effect on the card
/// where it is that the spell would not have, CR 400.7, and no way it is cast by that gives it effects, `by`), it is read
/// there, with nothing put on the stack.
///
/// `x`: the X the cast announces (`announced_x_of`, `terms_announce_x`), which may give the spell a mana value the bans
/// allow (CR 601.3a, 202.3e: Brisela, Voice of Nightmares' "mana value 3 or less" lets Walking Ballista be begun, an X of 2
/// making it 4), so it is forbidden only where no X it could be announced with lifts them (`allowed_with_some_x_as_cast`).
/// With no X to announce it is judged with X 0 (CR 107.3b). Either way the spell is judged again with its X announced once
/// its proposal is complete, and the cast taken back where a ban forbids it then (CR 601.6, `cast`).
pub(super) fn forbidden_as_cast(cx: &mut Cx, bans: &static_rules::SpellBans, card: ObjectId, face: Option<CardId>, by: Option<Grant>, player: PlayerId, x: AnnouncedX) -> bool {
    if bans.is_empty() {
        return false;
    }
    if bans.legendary_only_and_local()
        && by.is_none_or(|g| !way_changes_spell(cx, cx.cards(), g, player))
        && !own_characteristic_defining(cx, card)
        && !cx.s().effects.iter().any(|e| e.affected == card)
    {
        let cx: &Cx = cx;
        let _face_up = layers::judged_face_up(cx.s(), card);
        let chars = match face {
            Some(face) => layers::chars_as_face(cx.cards(), cx.s(), &cx.g.log, card, face),
            None => cx.chars(card),
        };
        return static_rules::legendary_instant_or_sorcery(&chars);
    }
    if x == AnnouncedX::NONE {
        return ops::as_cast(cx, card, face, by, player, |cx| static_rules::spell_forbidden(&*cx, bans, player, card));
    }
    let def = cx.card(face.unwrap_or(cx.s().obj(card).card));
    ops::as_cast(cx, card, face, by, player, |cx| {
        !allowed_with_some_x_as_cast(cx, player, card, def, x, |q| !static_rules::spell_forbidden(q, bans, player, card))
    })
}

/// Whether `allowed` holds of `card`, a spell `player` begins to cast as `def` (on the stack for the question,
/// `ops::as_cast`), with some X its proposal could announce (CR 601.3a, 202.3e): first with X 0; then, where that answer read
/// the spell's mana value (`WithX`) and its mana cost has {X}, with each X it could be announced as (`x_rules::values`: 1 or
/// more where X can't be 0, CR 107.3a; no more than its text allows; a player's value where its text defines X, CR 107.3c),
/// none past what any payment could reach (`x_bound`, or what pays an X that measures it, `AnnouncedX::measured`: an X no payment
/// reaches can't complete the cast, CR 601.2h) nor past a mana value of `MOST_MANA_VALUE_TRIED` (where some mana ability's yield can't be told, the only bound; KI-170).
/// An X its text defines is what it is, whatever is paid (CR 107.3b-c), so nothing bounds it.
fn allowed_with_some_x_as_cast(cx: &Cx, player: PlayerId, card: ObjectId, def: &CardDef, x: AnnouncedX, allowed: impl Fn(&dyn Query) -> bool) -> bool {
    let as_zero = WithX { q: cx, spell: card, more: 0, read: std::cell::Cell::new(false) };
    let at_zero = allowed(&as_zero);
    let cost = cx.mana_cost(card);
    let per = u32::from(cost.x);
    if !as_zero.read.get() || per == 0 {
        return at_zero;
    }
    let most = if crate::x_rules::defines(def.x_rule) {
        u32::MAX
    } else {
        let most = MOST_MANA_VALUE_TRIED.saturating_sub(cx.mana_value(card)) / per;
        let in_mana = if x.mana { x_bound(cx, player, card, cost, per, &[], 0).unwrap_or(most) } else { 0 };
        most.min(in_mana.max(x.measured))
    };
    let asker = Asker::spell(card, player);
    crate::x_rules::values(cx, &asker, def.x_rule, &[], least_x(def.x_cant_be_zero), most)
        .take_while(|&n| n <= most)
        .any(|n| if n == 0 { at_zero } else { allowed(&WithX { q: cx, spell: card, more: per * n, read: std::cell::Cell::new(false) }) })
}

/// Whether `legal` holds of `card`, a spell `player` begins to cast as `def` (on the stack for the question, `ops::as_cast`),
/// with some X its proposal could announce (`x`): its modes and targets are chosen once X is (CR 601.2b-c), so where the mana
/// value X gives it decides what it may target (CR 202.3e, `layers::targeting_reads_mana_value`), it may be begun if any X makes
/// an announcement legal. Whether that X could be paid for is not asked: the payment finds it (CR 601.2h). The X's tried end two past
/// the first value `ManaValueSet` holds by its parity alone, so they reach every mana value a protection can tell from another.
pub(super) fn legal_with_some_x(cx: &mut Cx, player: PlayerId, card: ObjectId, def: &CardDef, x: AnnouncedX, legal: &mut dyn FnMut(&mut Cx) -> bool) -> bool {
    let per = u32::from(cx.mana_cost(card).x);
    if x == AnnouncedX::NONE || per == 0 || !layers::targeting_reads_mana_value(cx.cards(), cx.s(), &cx.g.log) {
        return legal(cx);
    }
    let most = ManaValueSet::TAIL.saturating_sub(cx.mana_value(card)) / per + 2;
    let most = if x.mana { most } else { most.min(x.measured) };
    let values = crate::x_rules::values(cx, &Asker::spell(card, player), def.x_rule, &[], least_x(def.x_cant_be_zero), most);
    for n in values {
        cx.st().update_obj(card, |o| o.x = n);
        if legal(cx) {
            return true;
        }
    }
    false
}

/// The X its mana value reads that the cast `o` of `card` by `player` announces (CR 107.3a, 202.3e): the face it casts has
/// {X} in its mana cost, and the cost its way pays has an X to announce (`cast_parts`), {X} or what it measures - none where it
/// is cast without paying its mana cost or for an alternative cost with no X, its X 0 (CR 107.3b) - or its text defines X (CR
/// 107.3c).
fn announced_x_of(cx: &Cx, player: PlayerId, o: &ActionOption, card: ObjectId) -> AnnouncedX {
    let def = cast_face(cx.card(cx.s().obj(card).card), o.index);
    if def.cost.x == 0 {
        return AnnouncedX::NONE;
    }
    if crate::x_rules::defines(def.x_rule) {
        return AnnouncedX { mana: true, measured: 0 };
    }
    let granted = |way: &Given<GrantedWay>, face: CardId| {
        let _face_up = layers::judged_face_up(cx.s(), card);
        granted_way_cost(cx, way, card, face, o.index, player)
    };
    cast_parts_by(cx, cx.cards(), player, o, card, granted).map_or(AnnouncedX::NONE, |parts| AnnouncedX {
        mana: parts.base.x > 0,
        measured: spell_measured_most(cx, card, player, parts.way.parts.iter()),
    })
}

/// Whether a cast as an effect resolves by `terms` pays a cost with an X to announce (CR 107.3a-b): its mana cost - nothing
/// paid instead, no life, card or energy rather than it - or a cost paid instead that has an {X} of its own, not one the permission
/// defines (`ManaCost::x_defined`).
pub(crate) fn terms_announce_x(terms: &CastTerms) -> bool {
    terms.instead.map_or(terms.life == 0 && terms.discard == 0 && terms.energy.is_none(), |instead| instead.x > 0 && !instead.x_defined)
}

/// The casts among `options` judged as the spells they would be (CR 601.2a-c): a spell is put on the stack before its modes
/// and targets are announced, as the face it is cast as (CR 709.3, 716.3, 712.6, 721.3) with the effects that apply to it
/// there, and what may be targeted is judged on that spell (`ops::as_cast`). The offer judged the card where it is on
/// everything that does not read it (`layers::can_target`); where something on the board reads the spell that would target
/// it (`layers::targeting_readers`), each cast with targets is judged again there: its targets announced with it
/// are those both judgements allow, and one with no legal announcement there is not offered. A cast that announces an X its
/// targets' legality turns on is offered where some X allows an announcement (`legal_with_some_x`), its target chosen after X
/// rather than with the cast (`targets_with_way`).
pub(crate) fn casts_judged_on_the_stack(cx: &mut Cx, player: PlayerId, options: &mut Vec<ActionOption>) {
    // Overload (CR 702.96a) has "each" for "target": nothing is targeted.
    let judged = |o: &ActionOption, cx: &Cx| {
        o.kind == ActionKind::CastSpell
            && o.index != WAY_OVERLOAD
            && o.source.is_some_and(|card| {
                let printed = cx.s().obj(card).card;
                let face = cast_face(cx.card(printed), o.index);
                !matches!(cx.s().obj(card).zone.kind(), ZoneKind::Battlefield | ZoneKind::Stack)
                    && (face.modal.is_some() || !cx.cards().spell_targets_by_way(printed, face, o.index).is_empty())
            })
    };
    if !options.iter().any(|o| judged(o, cx)) {
        return;
    }
    let Some(readers) = layers::targeting_readers(cx.cards(), cx.s(), &cx.g.log) else { return };
    let mut kept = Vec::with_capacity(options.len());
    for mut o in std::mem::take(options) {
        if judged(&o, cx)
            && let Some(card) = o.source
        {
            let whole = cx.card(cx.s().obj(card).card);
            let face = cast_face(whole, o.index);
            let announced = targets_with_way(cx, player, cx.s().obj(card).card, face, o.index);
            // Targets announced with the cast, none of which anything refuses for the spell targeting it, are its own there.
            if announced && !o.target_candidates.iter().any(|&t| readers.read_by(t)) {
                kept.push(o);
                continue;
            }
            let Some(candidates) = targets_on_the_stack(cx, player, &o, card) else { continue };
            if announced {
                o.target_candidates.retain(|t| candidates.contains(t));
                if o.target_candidates.is_empty() && !o.targets_optional {
                    continue;
                }
            } else {
                // A target chosen after X is asked for then, not named with the cast.
                (o.targets_required, o.targets_optional) = (0, false);
                o.target_candidates.clear();
            }
        }
        kept.push(o);
    }
    *options = kept;
}

/// The targets that would be announced with the cast `o` of `card` by `player`, judged on the stack as the spell it would be
/// (`ops::as_cast`): those of the face it casts, whatever lets it be cast now. `None` where its modes and targets could not be announced.
pub(crate) fn targets_on_the_stack(cx: &mut Cx, player: PlayerId, o: &ActionOption, card: ObjectId) -> Option<Vec<Target>> {
    let whole = cx.card(cx.s().obj(card).card);
    let face = cast_face(whole, o.index);
    let face_id = (!std::ptr::eq(face, whole)).then(|| cx.card_id(face));
    let by = way_of_spell(cx, cx.cards(), o.granted_by, player);
    let x = announced_x_of(cx, player, o, card);
    ops::as_cast(cx, card, face_id, by, player, |cx| {
        let mut there = ActionOption::on(ActionKind::CastSpell, card, o.index);
        let legal = legal_with_some_x(cx, player, card, face, x, &mut |cx| {
            there = ActionOption::on(ActionKind::CastSpell, card, o.index);
            offer_begun(cx, &Asker::spell(card, player), face, &mut there)
        });
        legal.then_some(there.target_candidates)
    })
}

/// The face `def` is of the card `card`, where it is one of its faces rather than the card itself (an Adventure, an Omen, a
/// back face, a bestowed Aura, a half): what the cost changes judge it as (CR 716.4, 721.3a, 709.3, 712.6a); and the face-down
/// values (CR 708.2) of a card cast face down (CR 702.37c, 702.168b, 708.4), a colorless 2/2 creature spell as it is costed. A
/// spell on the stack is already what it was cast as, and is read as it is there.
pub(crate) fn face_of(cx: &Cx, card: ObjectId, def: &CardDef) -> Option<CardId> {
    if cx.s().obj(card).zone.is(ZoneKind::Stack) {
        return None;
    }
    let whole = cx.card(cx.s().obj(card).card);
    if let Some(f) = (1..=whole.ways.len() as u8).filter_map(|way| face_down_values_of(whole, way)).find(|&f| std::ptr::eq(f, def)) {
        return Some(cx.card_id(f));
    }
    let faces = [whole.adventure, whole.omen, whole.back, whole.bestow, whole.split.map(|s| s.0), whole.split.map(|s| s.1), cantrip_api::prototyped_face(whole)];
    faces.into_iter().flatten().find(|&f| std::ptr::eq(f, def)).map(|f| cx.card_id(f))
}

/// The game as the cost changes of a spell read it when the spell is judged before it is cast: the card in hand has the
/// characteristics of the face it would be cast as, the only spell it would be on the stack (CR 716.4, 709.3, 712.6a).
pub(crate) struct AsFace<'a> {
    pub(crate) cx: &'a Cx<'a>,
    pub(crate) spell: ObjectId,
    pub(crate) face: CardId,
}

impl Query for AsFace<'_> {
    fn words(&self, id: ObjectId) -> Words {
        if id == self.spell { cantrip_api::words(self.card_table(), self.state(), id) } else { Query::words(self.cx, id) }
    }

    fn others_text(&self) -> OthersText<'_> {
        self.cx.others_text()
    }

    fn can_attach_to(&self, attachment: ObjectId, host: ObjectId) -> bool {
        crate::attach::host_allows(self, attachment, host, true)
    }

    fn enchanting_forbidden(&self, host: ObjectId, aura: ObjectId, attaching: bool) -> bool {
        self.cx.enchanting_forbidden(host, aura, attaching)
    }

    fn ability_giver(&self, asker: &Asker) -> Option<ObjectId> {
        self.cx.ability_giver(asker)
    }

    fn can_untap(&self, permanent: ObjectId) -> bool {
        self.cx.can_untap(permanent)
    }

    fn can_gain_life(&self, player: PlayerId) -> bool {
        self.cx.can_gain_life(player)
    }

    fn goaders(&self, creature: ObjectId) -> Vec<PlayerId> {
        self.cx.goaders(creature)
    }

    fn colorless_as_damage_source(&self, source: ObjectId, colors: ColorSet) -> bool {
        self.cx.colorless_as_damage_source(source, colors)
    }

    fn has_granted_way(&self, card: ObjectId) -> bool {
        let as_cast = (card == self.spell).then(|| has_granted_way_as_cast(self.cx, card, Some(self.face))).flatten();
        as_cast.unwrap_or_else(|| self.cx.has_granted_way(card))
    }

    fn has_madness(&self, card: ObjectId) -> bool {
        self.cx.has_madness(card)
    }

    fn has_given_flashback(&self, card: ObjectId) -> bool {
        self.cx.has_given_flashback(card)
    }

    fn casting_for(&self, spell: ObjectId, kind: WayKind) -> bool {
        self.cx.casting_for(spell, kind)
    }

    fn mana_could_pay(&self, mana: &[(Mana, u32, bool)], at_most: u32, cost: &ManaCost) -> bool {
        crate::mana::search::mana_could_pay(mana, at_most, cost)
    }

    fn producible_types(&self, permanent: ObjectId) -> (ColorSet, bool) {
        self.cx.producible_types(permanent)
    }

    fn seen_by_all(&self, id: ObjectId) -> bool {
        self.cx.seen_by_all(id)
    }

    fn speculate_resolution(&self, item: Target, settled: &dyn Fn(&cantrip_api::Speculated<'_>) -> bool, visit: &mut dyn FnMut(&cantrip_api::Speculated<'_>) -> std::ops::ControlFlow<()>) -> cantrip_api::Speculation<()> {
        self.cx.speculate_resolution(item, settled, visit)
    }

    fn linked_card(&self, card: CardId) -> CardId {
        self.cx.linked_card(card)
    }

    fn names_its_source(&self, waiting: Waiting) -> bool {
        self.cx.names_its_source(waiting)
    }

    fn text_linked(&self, source: ObjectId) -> Linked {
        self.cx.text_linked(source)
    }

    fn state(&self) -> &GameState {
        self.cx.s()
    }

    fn instructing(&self) -> Option<&StackItem> {
        self.cx.instructing()
    }

    fn activation_under_way(&self) -> Option<ActivationUnderWay> {
        self.cx.activation_under_way()
    }

    fn is_being_declared_as_attacker(&self, id: ObjectId) -> bool {
        self.cx.is_being_declared_as_attacker(id)
    }

    fn effect_controller(&self) -> Option<PlayerId> {
        self.cx.effect_controller()
    }

    /// A nonmodal double-faced card judged as its back face, as it would be cast transformed, has its front face's mana value
    /// (CR 712.6b, 202.3b); any other face its own.
    fn mana_value(&self, id: ObjectId) -> u32 {
        let front = self.cx.card(self.cx.s().obj(id).card);
        match front.back {
            Some(back) if id == self.spell && !back.has_cost && !front.back_land && std::ptr::eq(self.cx.card(self.face), back) => front.cost.mana_value(),
            _ => cantrip_api::mana_value_of(&|c| self.cx.card(c), self.cx.s(), id, &self.chars(id)),
        }
    }

    fn card(&self, id: CardId) -> &'static CardDef {
        self.cx.card(id)
    }

    fn card_table(&self) -> &CardTable {
        self.cx.card_table()
    }

    fn chars(&self, id: ObjectId) -> Chars {
        if id == self.spell { layers::chars_as_face(self.cx.cards(), self.cx.s(), &self.cx.g.log, id, self.face) } else { self.cx.chars(id) }
    }

    fn token_chars(&self, card: CardId, copy: Option<Copiable>) -> Chars {
        self.cx.token_chars(card, copy)
    }

    fn copiable_colors(&self, id: ObjectId) -> ColorSet {
        self.cx.copiable_colors(id)
    }

    fn card_id(&self, def: &'static CardDef) -> CardId {
        self.cx.card_id(def)
    }

    fn lost_all_abilities(&self, id: ObjectId) -> bool {
        self.cx.lost_all_abilities(id)
    }

    fn events(&self) -> &[Record] {
        self.cx.events()
    }

    fn can_target(&self, asker: &Asker, target: Target) -> bool {
        self.cx.can_target(asker, target)
    }

    fn things_it_could_target(&self, of: Target) -> Vec<Target> {
        self.cx.things_it_could_target(of)
    }
}

/// The faces a card may be cast as (CR 709.3, 716.3, 721.3, 712.6a, 719.3), each with the way number a cast of it has: a split
/// card's two halves (the card itself is never cast), otherwise the card and its Adventure or Omen, its back face and its
/// prototyped face, if it has them. Prototype functions wherever the card could be cast from (the ruling), the face it
/// casts judged alone (CR 719.3a).
pub(super) fn faces_to_cast(def: &'static CardDef) -> impl Iterator<Item = (u8, &'static CardDef)> {
    let (split, whole) = (def.split, def.split.is_none());
    [
        split.map(|(left, _)| (WAY_SPLIT_LEFT, left)),
        split.map(|(_, right)| (WAY_SPLIT_RIGHT, right)),
        whole.then_some((0, def)),
        def.adventure.filter(|_| whole).map(|a| (WAY_ADVENTURE, a)),
        def.omen.filter(|_| whole).map(|o| (WAY_OMEN, o)),
        def.back.filter(|b| whole && b.has_cost).map(|b| (WAY_BACK_FACE, b)),
        cantrip_api::prototyped_face(def).filter(|_| whole).map(|f| (WAY_PROTOTYPE, f)),
    ]
    .into_iter()
    .flatten()
}

/// The face of the card `whole` a cast by the way `way` casts (CR 709.3, 716.3, 721.3, 712.6a, 702.103b): an inset face (an
/// Adventure, an Omen), a back face, a bestowed Aura, one half of a split card, the face-down values a morph or disguise
/// casts it as (CR 702.37c, 702.168b, 708.4), the prototyped face (CR 719.3b), or the card itself.
pub(crate) fn cast_face(whole: &'static CardDef, way: u8) -> &'static CardDef {
    if let Some(values) = face_down_values_of(whole, way) {
        return values;
    }
    let back = back_face_of(whole, way);
    let bestow = if way == WAY_BESTOW { whole.bestow } else { None };
    let half = match (way, whole.split) {
        (WAY_SPLIT_LEFT, Some((left, _))) => Some(left),
        (WAY_SPLIT_RIGHT, Some((_, right))) => Some(right),
        _ => None,
    };
    let prototyped = if way == WAY_PROTOTYPE { cantrip_api::prototyped_face(whole) } else { None };
    whole.inset_face(way).or(back).or(bestow).or(half).or(prototyped).or_else(|| mutating_face_of(whole, way)).unwrap_or(whole)
}

/// The back face the card `whole` cast by the way `way` is cast as: a modal double-faced card's (CR 712.8b), one cast
/// transformed as an effect resolves (CR 712.8a), or one cast transformed or converted by a way of its own (`WayKind::casts_back_face`: CR 702.146a, 702.162a, 712.8a).
pub(super) fn back_face_of(whole: &'static CardDef, way: u8) -> Option<&'static CardDef> {
    let own = || (way as usize).checked_sub(1).and_then(|n| whole.ways.get(n));
    if way == WAY_BACK_FACE || way == WAY_TRANSFORMED || own().is_some_and(|w| w.kind.casts_back_face()) { whole.back } else { None }
}

/// The mutating face the card `whole` cast by its own way `way` is cast as, where that way is its mutate (CR 702.140a): the
/// card as a mutating creature spell, targeting a non-Human creature with the same owner (`cantrip_api::mutating_face`).
pub(super) fn mutating_face_of(whole: &'static CardDef, way: u8) -> Option<&'static CardDef> {
    let w = whole.ways.get((way as usize).checked_sub(1)?)?;
    if w.kind == WayKind::Mutate { cantrip_api::mutating_face(whole) } else { None }
}

/// The face-down values the card `whole` cast by its own way `way` is cast as, where that way casts it face down (CR 702.37c,
/// 702.168b, 708.4): a 2/2 creature with no text, no name, no subtypes and no mana cost for morph and megamorph
/// (`intrinsic::MORPHED`), with ward {2} for disguise (`intrinsic::DISGUISED`).
pub(super) fn face_down_values_of(whole: &'static CardDef, way: u8) -> Option<&'static CardDef> {
    // Cast face down by an effect with no way of its own (CR 708.4): the 2/2 with no text, no name, no subtypes and no mana
    // cost of CR 708.2a, which may be turned up by morph where it would have it face up as any face-down permanent may.
    if way == WAY_FACE_DOWN {
        return Some(&cantrip_api::intrinsic::MORPHED);
    }
    let w = whole.ways.get((way as usize).checked_sub(1)?)?;
    match w.kind {
        WayKind::Morph | WayKind::Megamorph => Some(&cantrip_api::intrinsic::MORPHED),
        WayKind::Disguise => Some(&cantrip_api::intrinsic::DISGUISED),
        _ => None,
    }
}

/// Any query, as a spell judged before it is cast reads the game (`AsFace`): the card has the characteristics of `face`.
pub(crate) struct QueryAsFace<'a> {
    pub(crate) q: &'a dyn Query,
    pub(crate) cards: &'a CardTable,
    pub(crate) spell: ObjectId,
    pub(crate) face: CardId,
}

impl Query for QueryAsFace<'_> {
    fn words(&self, id: ObjectId) -> Words {
        if id == self.spell { cantrip_api::words(self.card_table(), self.state(), id) } else { self.q.words(id) }
    }

    fn others_text(&self) -> OthersText<'_> {
        self.q.others_text()
    }

    fn can_attach_to(&self, attachment: ObjectId, host: ObjectId) -> bool {
        crate::attach::host_allows(self, attachment, host, true)
    }

    fn enchanting_forbidden(&self, host: ObjectId, aura: ObjectId, attaching: bool) -> bool {
        self.q.enchanting_forbidden(host, aura, attaching)
    }

    fn ability_giver(&self, asker: &Asker) -> Option<ObjectId> {
        self.q.ability_giver(asker)
    }

    fn can_untap(&self, permanent: ObjectId) -> bool {
        self.q.can_untap(permanent)
    }

    fn can_gain_life(&self, player: PlayerId) -> bool {
        self.q.can_gain_life(player)
    }

    fn goaders(&self, creature: ObjectId) -> Vec<PlayerId> {
        self.q.goaders(creature)
    }

    fn colorless_as_damage_source(&self, source: ObjectId, colors: ColorSet) -> bool {
        self.q.colorless_as_damage_source(source, colors)
    }

    fn has_granted_way(&self, card: ObjectId) -> bool {
        self.q.has_granted_way(card)
    }

    fn has_madness(&self, card: ObjectId) -> bool {
        self.q.has_madness(card)
    }

    fn has_given_flashback(&self, card: ObjectId) -> bool {
        self.q.has_given_flashback(card)
    }

    fn casting_for(&self, spell: ObjectId, kind: WayKind) -> bool {
        self.q.casting_for(spell, kind)
    }

    fn mana_could_pay(&self, mana: &[(Mana, u32, bool)], at_most: u32, cost: &ManaCost) -> bool {
        crate::mana::search::mana_could_pay(mana, at_most, cost)
    }

    fn producible_types(&self, permanent: ObjectId) -> (ColorSet, bool) {
        self.q.producible_types(permanent)
    }

    fn seen_by_all(&self, id: ObjectId) -> bool {
        self.q.seen_by_all(id)
    }

    fn speculate_resolution(&self, item: Target, settled: &dyn Fn(&cantrip_api::Speculated<'_>) -> bool, visit: &mut dyn FnMut(&cantrip_api::Speculated<'_>) -> std::ops::ControlFlow<()>) -> cantrip_api::Speculation<()> {
        self.q.speculate_resolution(item, settled, visit)
    }

    fn linked_card(&self, card: CardId) -> CardId {
        self.q.linked_card(card)
    }

    fn names_its_source(&self, waiting: Waiting) -> bool {
        self.q.names_its_source(waiting)
    }

    fn text_linked(&self, source: ObjectId) -> Linked {
        self.q.text_linked(source)
    }

    fn state(&self) -> &GameState {
        self.q.state()
    }

    fn instructing(&self) -> Option<&StackItem> {
        self.q.instructing()
    }

    fn activation_under_way(&self) -> Option<ActivationUnderWay> {
        self.q.activation_under_way()
    }

    fn is_being_declared_as_attacker(&self, id: ObjectId) -> bool {
        self.q.is_being_declared_as_attacker(id)
    }

    fn effect_controller(&self) -> Option<PlayerId> {
        self.q.effect_controller()
    }

    fn card(&self, id: CardId) -> &'static CardDef {
        self.q.card(id)
    }

    fn card_table(&self) -> &CardTable {
        self.q.card_table()
    }

    fn chars(&self, id: ObjectId) -> Chars {
        if id == self.spell { layers::chars_as_face(self.cards, self.q.state(), self.q.events(), id, self.face) } else { self.q.chars(id) }
    }

    fn mana_value(&self, id: ObjectId) -> u32 {
        if id == self.spell { mana_value_of(&|card| self.card(card), self.state(), id, &self.chars(id)) } else { self.q.mana_value(id) }
    }

    fn token_chars(&self, card: CardId, copy: Option<Copiable>) -> Chars {
        self.q.token_chars(card, copy)
    }

    fn copiable_colors(&self, id: ObjectId) -> ColorSet {
        self.q.copiable_colors(id)
    }

    fn card_id(&self, def: &'static CardDef) -> CardId {
        self.q.card_id(def)
    }

    fn lost_all_abilities(&self, id: ObjectId) -> bool {
        self.q.lost_all_abilities(id)
    }

    fn events(&self) -> &[Record] {
        self.q.events()
    }

    fn can_target(&self, asker: &Asker, target: Target) -> bool {
        self.q.can_target(asker, target)
    }

    fn things_it_could_target(&self, of: Target) -> Vec<Target> {
        self.q.things_it_could_target(of)
    }
}

/// Any query, with `spell` - a card not yet cast - given the mana value it would have with an X announced, `more` the mana
/// the X adds (CR 202.3e), and noting whether its mana value was read (`read`).
pub(crate) struct WithX<'a> {
    pub(crate) q: &'a dyn Query,
    pub(crate) spell: ObjectId,
    pub(crate) more: u32,
    pub(crate) read: std::cell::Cell<bool>,
}

impl Query for WithX<'_> {
    fn words(&self, id: ObjectId) -> Words {
        self.q.words(id)
    }

    fn others_text(&self) -> OthersText<'_> {
        self.q.others_text()
    }

    fn can_attach_to(&self, attachment: ObjectId, host: ObjectId) -> bool {
        crate::attach::host_allows(self, attachment, host, true)
    }

    fn enchanting_forbidden(&self, host: ObjectId, aura: ObjectId, attaching: bool) -> bool {
        self.q.enchanting_forbidden(host, aura, attaching)
    }

    fn ability_giver(&self, asker: &Asker) -> Option<ObjectId> {
        self.q.ability_giver(asker)
    }

    fn can_untap(&self, permanent: ObjectId) -> bool {
        self.q.can_untap(permanent)
    }

    fn can_gain_life(&self, player: PlayerId) -> bool {
        self.q.can_gain_life(player)
    }

    fn goaders(&self, creature: ObjectId) -> Vec<PlayerId> {
        self.q.goaders(creature)
    }

    fn colorless_as_damage_source(&self, source: ObjectId, colors: ColorSet) -> bool {
        self.q.colorless_as_damage_source(source, colors)
    }

    fn has_granted_way(&self, card: ObjectId) -> bool {
        self.q.has_granted_way(card)
    }

    fn has_madness(&self, card: ObjectId) -> bool {
        self.q.has_madness(card)
    }

    fn has_given_flashback(&self, card: ObjectId) -> bool {
        self.q.has_given_flashback(card)
    }

    fn casting_for(&self, spell: ObjectId, kind: WayKind) -> bool {
        self.q.casting_for(spell, kind)
    }

    fn mana_could_pay(&self, mana: &[(Mana, u32, bool)], at_most: u32, cost: &ManaCost) -> bool {
        crate::mana::search::mana_could_pay(mana, at_most, cost)
    }

    fn producible_types(&self, permanent: ObjectId) -> (ColorSet, bool) {
        self.q.producible_types(permanent)
    }

    fn seen_by_all(&self, id: ObjectId) -> bool {
        self.q.seen_by_all(id)
    }

    fn speculate_resolution(&self, item: Target, settled: &dyn Fn(&cantrip_api::Speculated<'_>) -> bool, visit: &mut dyn FnMut(&cantrip_api::Speculated<'_>) -> std::ops::ControlFlow<()>) -> cantrip_api::Speculation<()> {
        self.q.speculate_resolution(item, settled, visit)
    }

    fn linked_card(&self, card: CardId) -> CardId {
        self.q.linked_card(card)
    }

    fn names_its_source(&self, waiting: Waiting) -> bool {
        self.q.names_its_source(waiting)
    }

    fn text_linked(&self, source: ObjectId) -> Linked {
        self.q.text_linked(source)
    }

    fn state(&self) -> &GameState {
        self.q.state()
    }

    fn instructing(&self) -> Option<&StackItem> {
        self.q.instructing()
    }

    fn activation_under_way(&self) -> Option<ActivationUnderWay> {
        self.q.activation_under_way()
    }

    fn is_being_declared_as_attacker(&self, id: ObjectId) -> bool {
        self.q.is_being_declared_as_attacker(id)
    }

    fn effect_controller(&self) -> Option<PlayerId> {
        self.q.effect_controller()
    }

    fn card(&self, id: CardId) -> &'static CardDef {
        self.q.card(id)
    }

    fn card_table(&self) -> &CardTable {
        self.q.card_table()
    }

    fn chars(&self, id: ObjectId) -> Chars {
        self.q.chars(id)
    }

    fn mana_value(&self, id: ObjectId) -> u32 {
        if id != self.spell {
            return self.q.mana_value(id);
        }
        self.read.set(true);
        self.q.mana_value(id) + self.more
    }

    fn token_chars(&self, card: CardId, copy: Option<Copiable>) -> Chars {
        self.q.token_chars(card, copy)
    }

    fn copiable_colors(&self, id: ObjectId) -> ColorSet {
        self.q.copiable_colors(id)
    }

    fn card_id(&self, def: &'static CardDef) -> CardId {
        self.q.card_id(def)
    }

    fn lost_all_abilities(&self, id: ObjectId) -> bool {
        self.q.lost_all_abilities(id)
    }

    fn events(&self) -> &[Record] {
        self.q.events()
    }

    fn can_target(&self, asker: &Asker, target: Target) -> bool {
        self.q.can_target(asker, target)
    }

    fn things_it_could_target(&self, of: Target) -> Vec<Target> {
        self.q.things_it_could_target(of)
    }
}

#[cfg(test)]
#[test]
fn projected_face_attachment_preserves_the_views_mana_value() {
    crate::non_target_attachment_tests::check_projected_face_attachment(|cx, spell, host, face| {
        let view = AsFace { cx, spell, face };
        (view.mana_value(spell), view.can_attach_to(spell, host))
    });
}

#[cfg(test)]
mod view_text_tests {
    use super::*;
    use crate::cast::payable::{Announcing, Watch, Watching};
    use crate::given_words_tests::*;

    /// Every view over the game as one ability of an object is read says that ability's words, and the object's own for as long as
    /// another ability is asked through it (`Query::others_text`).
    #[test]
    fn a_view_reads_one_abilitys_text_and_the_others() {
        let mut g = game_with(&[]);
        let (source, spell) = (put(&mut g, &FILLER), put_in(&mut g, &BEAR, Zone::hand(YOU)));
        change(&mut g, source, Subtype::Goblin, Subtype::Elf);
        let face = g.cards.id_of(&BEAR);
        let mut c = cx(&mut g);
        c.own_text(true, |cx| {
            cx.g.effect_words.set(Some((source, Words::NONE, 0, None)));
            let cx: &Cx = cx;
            let watching = Watching { alike: Default::default(), told: Default::default(), reads_x: Default::default() };
            let link = Linked { object: source, text: face, acquired: Acquired::OWN };
            let then = crate::settle::Then::none();
            let views: [(&str, &dyn Query); 11] = [
                ("the game", cx),
                ("as a spell", &AsSpell { q: cx, spell, chars: cx.chars(spell) }),
                ("with another's words", &WithWords { q: cx, source: spell, words: Words::NONE, into: Target::None, value: 0, player: None }),
                ("announcing", &Announcing { q: cx, cards: cx.cards(), spell, obj: cx.s().obj(spell).clone() }),
                ("watched", &Watch { q: cx, w: &watching, spell: None }),
                ("as a face", &AsFace { cx, spell, face }),
                ("as a face, of a view", &QueryAsFace { q: cx, cards: cx.cards(), spell, face }),
                ("with an X", &WithX { q: cx, spell, more: 1, read: Default::default() }),
                ("as a component", &crate::merge::AsText { q: cx, source, link }),
                ("given", &crate::resolve::Given::worded(cx, None)),
                ("as it was", &crate::settle::BoardThen { q: cx, then: &then }),
            ];
            for (name, view) in views {
                let goblin = || view.words(source).subtype(Subtype::Goblin);
                assert_eq!(goblin(), Subtype::Goblin, "{name}: the ability's");
                {
                    let _others = view.others_text();
                    assert_eq!(goblin(), Subtype::Elf, "{name}: its own");
                }
                assert_eq!(goblin(), Subtype::Goblin, "{name}: the ability's again");
            }
        });
    }

    fn a_creature(q: &dyn Query, _: &Asker, t: Target) -> bool {
        matches!(t, Target::Object(id) if q.is_on_battlefield(id) && q.chars(id).is(CardType::Creature))
    }

    fn from_three_or_less(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
        chars.protect_from_mana_values(ManaValueSet::at_least(4).others());
    }

    fn itself(_: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
        source == affected
    }

    /// "{X}{R}: target creature", its target its only one.
    static X_INSTANT: CardDef = CardDef {
        name: "X Target Test Instant",
        cost: mana("{X}{R}"),
        types: TypeSet::of(&[CardType::Instant]),
        spell: spell(&[target(a_creature)], nothing),
        ..CardDef::BLANK
    };

    /// "Protection from mana value 3 or less" (Reaver Titan's).
    static SHIELDED: CardDef = CardDef {
        name: "X Target Test Shielded",
        types: TypeSet::of(&[CardType::Creature]),
        power: Some(2),
        toughness: Some(2),
        statics: &[static_ability(Layer::Ability, itself, from_three_or_less, "Protection from mana value 3 or less")],
        ..CardDef::BLANK
    };

    /// CR 601.2b-c, 202.3e, 702.16b: the target of a spell with {X} is named with its cast, but where a protection from mana
    /// values is on the battlefield; then it is offered where some X could target it - with no mana to pay for any - and
    /// chosen after X, and each X is judged with the mana value it makes.
    #[test]
    fn a_target_waits_for_x_only_where_its_mana_value_could_matter() {
        let mut g = game_with(&[&X_INSTANT, &SHIELDED]);
        let (bear, card) = (put(&mut g, &BEAR), put_in(&mut g, &X_INSTANT, Zone::hand(YOU)));
        to_priority(&mut g);
        let offer = |g: &mut crate::Game| {
            crate::actions::priority_options(&mut cx(g), YOU).into_iter().find(|o| o.kind == ActionKind::CastSpell && o.source == Some(card))
        };
        let ordinary = offer(&mut g).expect("offered at the Bear");
        assert_eq!((ordinary.targets_required, &ordinary.target_candidates[..]), (1, &[Target::Object(bear)][..]), "named with the cast");
        g.state.zone_remove(Zone::BATTLEFIELD, bear);
        let shielded = put(&mut g, &SHIELDED);
        let waiting = offer(&mut g).expect("offered, as an X of 3 or more may target it");
        assert_eq!((waiting.targets_required, waiting.target_candidates.len()), (0, 0), "chosen after X");
        let mut c = cx(&mut g);
        ops::as_cast(&mut c, card, None, None, YOU, |cx| {
            let asker = Asker::spell(card, YOU);
            assert!(!cx.can_target(&asker, Target::Object(shielded)), "X is 0 until it is announced");
            for x in 0..6 {
                let mut obj = cx.s().obj(card).clone();
                obj.x = x;
                let view = Announcing { q: cx, cards: cx.cards(), spell: card, obj };
                assert_eq!(view.can_target(&asker, Target::Object(shielded)), x >= 3, "X = {x}");
            }
        });
    }

    fn five(_: &dyn Query, _: &Asker, _: PlayerId) -> u32 {
        5
    }

    /// "{X}{B}, X is 5", its text defining X.
    static DEFINED_X: CardDef = CardDef {
        name: "Defined X Test Sorcery",
        cost: mana("{X}{B}"),
        types: TypeSet::of(&[CardType::Sorcery]),
        spell: spell(&[], nothing),
        x_rule: Some(XRule::OfPlayer { players: |_, asker, p| p == asker.controller, value: five }),
        ..CardDef::BLANK
    };

    /// "Spells with mana value 3 or less can't be cast."
    static BAN: CardDef = CardDef {
        name: "Defined X Test Ban",
        types: TypeSet::of(&[CardType::Artifact]),
        spell_rules: &[|q, _, _, spell| q.mana_value(spell) > 3],
        ..CardDef::BLANK
    };

    /// CR 107.3c, 601.3a, 202.3e: an X the text defines is that number whatever mana there is, so a ban it lifts keeps no one from
    /// beginning the cast, with no mana at all.
    #[test]
    fn an_x_the_text_defines_lifts_a_ban_whatever_mana_there_is() {
        let mut g = game_with(&[&DEFINED_X, &BAN]);
        let card = put_in(&mut g, &DEFINED_X, Zone::hand(YOU));
        put(&mut g, &BAN);
        to_priority(&mut g);
        let options = crate::actions::priority_options(&mut cx(&mut g), YOU);
        assert!(options.iter().any(|o| o.kind == ActionKind::CastSpell && o.source == Some(card)), "its mana value is 6");
    }

    /// "{X}{X}{X}{R}{R}: target creature": mana value 2, 5, ... 62, 65.
    static TRIPLE_X: CardDef = CardDef { name: "Triple X Target Test Instant", cost: mana("{X}{X}{X}{R}{R}"), ..X_INSTANT };

    fn from_all_but_the_great_odd(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
        chars.protect_from_mana_values(ManaValueSet::at_least(62).others().union(ManaValueSet::EVEN));
    }

    /// Protection from every mana value but the odd ones from 63 on.
    static NEARLY_ALL: CardDef = CardDef {
        name: "Triple X Target Test Shielded",
        statics: &[static_ability(Layer::Ability, itself, from_all_but_the_great_odd, "Protection from nearly each mana value")],
        ..SHIELDED
    };

    /// CR 601.2b-c, 202.3e: the X tried reach every mana value a protection can tell from the others, however much each X adds.
    #[test]
    fn every_mana_value_a_protection_tells_apart_is_tried() {
        let mut g = game_with(&[&TRIPLE_X, &NEARLY_ALL]);
        let card = put_in(&mut g, &TRIPLE_X, Zone::hand(YOU));
        put(&mut g, &NEARLY_ALL);
        to_priority(&mut g);
        let options = crate::actions::priority_options(&mut cx(&mut g), YOU);
        assert!(options.iter().any(|o| o.kind == ActionKind::CastSpell && o.source == Some(card)), "X = 21 makes it 65");
    }
}

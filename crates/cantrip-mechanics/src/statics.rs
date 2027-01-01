//! Pieces of static abilities (CR 604, 613) several printed cards use exactly as written.

use cantrip_api::*;

/// "Creatures you control" (CR 613.1f, layer 6): every creature under the source's controller's control, the source itself
/// among them ("creatures you control have ..." is not "other"). Judged on what the earlier layers made the object, so a
/// permanent that became a creature counts, and by control, not ownership. Both controllers are read through the view
/// (`LayerQuery::controller`, CR 613.1b), so a control-changing ability may use it. Nadu, Winged Wisdom and Samut, Hazoret's Champion
/// use it as `StaticDef::affects`.
pub fn your_creatures(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Creature) && q.controller(affected) == q.controller(source)
}

/// "Creatures you control of the chosen color" (CR 607.2d, 613.4c), as the color layer made them: a multicolored one included, a
/// colorless one never. Caged Sun, Heraldic Banner and Hall of Triumph print it, as `StaticDef::affects`.
pub fn your_creatures_of_the_chosen_color(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    q.state().chosen_color(q.linked_to(source)).is_some_and(|color| so_far.colors.has(color)) && your_creatures(q, source, affected, so_far)
}

/// "Commander creatures you control" (CR 903.3, 613.1f): `your_creatures` that are commanders, whoever owns them (rulings, 2015-11-04).
/// The commander flag is read from the object, not from what the earlier layers made it, so a commander stays a commander when it
/// stops being a creature. Bastion Protector, Guardian Augmenter, Bloodsworn Steward and Everett K. Ross, Hapless Attaché print it, as
/// `StaticDef::affects`.
pub fn your_commander_creatures(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    your_creatures(q, source, affected, so_far) && q.state().obj(affected).commander
}

/// "Creatures you control but don't own" (CR 108.3, 109.4, 613.1): `your_creatures` whose owner is another player. A token is owned by the
/// player who created it (CR 111.2), so one of yours is not. Laughing Jasper Flint, Garland, Royal Kidnapper and Don Andres, the
/// Renegade print it, as `StaticDef::affects`.
pub fn your_creatures_you_dont_own(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    your_creatures(q, source, affected, so_far) && q.state().obj(affected).owner != q.controller(source)
}

/// "Enchanted creatures you control" (CR 303.4, 613.1f): `your_creatures` with an Aura attached, whoever controls the Aura (a Role
/// token counts), judged on what the earlier layers made each object. A non-Aura enchantment is not attached to anything, so it
/// enchants nothing. A Tale for the Ages and Syr Armont, the Redeemer print it, as `StaticDef::affects`.
pub fn enchanted_creatures_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    your_creatures(q, source, affected, so_far)
        && q.state().battlefield().iter().any(|&id| q.state().obj(id).attached_to == Some(affected) && q.chars(id).has_subtype(Subtype::Aura))
}

/// "Creatures enchanted player controls ..." (CR 303.4, 613.1) as `StaticDef::affects`: every creature controlled by the player this
/// Aura is attached to, as the layers before make it a creature and give its control. Curse of Death's Hold (-1/-1) and
/// Overwhelming Splendor (no abilities, base 1/1) print it.
pub fn creatures_enchanted_player_controls(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Creature) && q.state().obj(source).attached_player == Some(q.controller(affected))
}

/// "During your turn, creatures you control ..." (CR 604.1, 613.1f): `your_creatures`, only while it is their controller's turn. Vibrating
/// Sphere (+2/+0) and Bedrock Tortoise (hexproof) print it, as `StaticDef::affects`.
pub fn your_creatures_during_your_turn(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    q.controller(source) == q.state().turn.active && your_creatures(q, source, affected, so_far)
}

/// "[Color] legendary creatures you control" (CR 604.1, 613.1f, layer 6): `your_creatures` that are legendary and `COLOR`
/// (`Color::Green as u8` and so on), all as the earlier layers made them, the color word read through the source's text
/// (CR 612). Adventurers' Guildhouse (green), Cathedral of Serra (white), Seafarer's Quay (blue), Mountain Stronghold (red)
/// and Unholy Citadel (black) print it.
pub fn colored_legendary_creatures_you_control<const COLOR: u8>(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    your_creatures(q, source, affected, so_far)
        && so_far.supertypes.legendary
        && so_far.colors.has(q.words(source).color(Color::ALL[COLOR as usize]))
}

/// "[Color] creatures you control" (CR 604.1, 613.4c): `your_creatures` that are `COLOR` (`Color::Green as u8` and so on) as the
/// earlier layers made them, the color word read through the source's text (CR 612.2). Kaysa, Jacques le Vert and Sylvan Anthem
/// (green) and Honor of the Pure (white) print it.
pub fn colored_creatures_you_control<const COLOR: u8>(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    your_creatures(q, source, affected, so_far) && so_far.colors.has(q.words(source).color(Color::ALL[COLOR as usize]))
}

/// "Creatures your opponents control" (CR 613.1f, layer 6): every creature, as the earlier layers made it, under the control of
/// a player other than the source's controller (CR 102.2), both read through the view (`LayerQuery::controller`, CR 613.1b). M.O.D.O.K.,
/// Melira, Sylvok Outcast and Mindwhisker use it as `StaticDef::affects`.
pub fn your_opponents_creatures(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Creature) && q.controller(affected) != q.controller(source)
}

/// "Creatures you control with +1/+1 counters on them" (CR 613.1f).
/// Agatha's Soul Cauldron and Vigorbloom Vanguard use it.
pub fn your_creatures_with_plus_one_counters(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    your_creatures(q, source, affected, so_far) && q.state().obj(affected).counters(CounterKind::PlusOne) > 0
}

/// "Face-down creatures you control get +0/+1." (Secret Plans) and "Face-down creatures you control have ..." (Etrata, Deadly
/// Fugitive) (CR 613.1f, 708.2a): `your_creatures` that are face down. A face-down permanent is a 2/2 colorless creature with
/// no text (CR 708.2a), so the creature check is the one the earlier layers make, and the face-down test reads the object itself.
pub fn face_down_creatures_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    q.state().obj(affected).face_down && your_creatures(q, source, affected, so_far)
}

/// "Equipped creatures you control" (CR 301.5a, 613.1f): `your_creatures` that an Equipment is attached to, whoever controls
/// the Equipment, judged on what the earlier layers made it (an animated Equipment still counts, one that stopped being an
/// Equipment does not). Firion, Wild Rose Warrior, Dalakos, Crafter of Wonders, Hexgold Hoverwings and Kemba, Kha Enduring print it.
pub fn equipped_creatures_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    your_creatures(q, source, affected, so_far)
        && q.state().battlefield().iter().any(|&id| q.state().obj(id).attached_to == Some(affected) && q.chars(id).has_subtype(Subtype::Equipment))
}

/// "Artifact creatures you control" (CR 613.1): Tempered Steel and Vraska, Soul of Stone use it;
/// `other_artifact_creatures_you_control` excludes the source from the same group.
pub fn your_artifact_creatures(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Artifact) && your_creatures(q, source, affected, so_far)
}

/// "Land creatures you control" (CR 613.1): a creature under the source's controller's control that is a land, as the earlier layers
/// made it (an earthbent land or an animated Mutavault among them). Aang at the Crossroads' back face and Blossoming Tortoise use it.
pub fn your_land_creatures(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Land) && your_creatures(q, source, affected, so_far)
}

/// "Other artifact creatures you control" (CR 613.1f): `your_artifact_creatures` without the source itself, judged on what the
/// earlier layers made the object. Krang, Utrom Warlord and Chrome Dome print it.
pub fn other_artifact_creatures_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    affected != source && your_artifact_creatures(q, source, affected, so_far)
}

/// "Other creatures you control" (CR 613.1f, layer 6): `your_creatures` without the source itself, judged on what the earlier
/// layers made the object. Hexing Squelcher, Ulvenwald Oddity and Suki, Courageous Rescuer use it as `StaticDef::affects`.
pub fn other_creatures_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    affected != source && your_creatures(q, source, affected, so_far)
}

/// "As long as you control exactly one creature, that creature ..." (CR 604.1, 613.6) as `StaticDef::affects`: `your_creatures`,
/// while the source's controller controls no other creature, as the earlier layers leave who controls what and what is a creature.
/// Homicidal Seclusion and Deadly Wanderings print it.
pub fn exactly_one_creature_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    your_creatures(q, source, affected, so_far)
        && !q.state().battlefield().iter().any(|&id| other_creatures_you_control(q, affected, id, &q.chars(id)))
}

/// "A transformed permanent" (CR 701.27h): a double-faced permanent with its back face up, however it came to show it, a modal
/// double-faced one included: the 2023-04-14 rulings, that those never are, are of the rules before modal double-faced cards could
/// transform (the 2025-09-19 rulings: "a change from previous rules"). A melded or merged permanent is none, whatever its
/// components are. Oculus Whelp and Gargantuan Slabhorn (Invasion of Pyrulea) print it.
pub fn is_a_transformed_permanent(state: &GameState, permanent: ObjectId) -> bool {
    state.obj(permanent).transformed && state.merge_of(permanent).is_none()
}

/// "Other colorless creatures you control" (CR 105.2c, 613.4c, layer 7c): `other_creatures_you_control` with no color, judged on
/// what the earlier layers made the object, so a face-down creature is one of them (CR 708.2a). It That Heralds the End,
/// Kozilek, the Broken Reality, Ruination Guide and Tide Drifter use it as `StaticDef::affects`.
pub fn other_colorless_creatures_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    other_creatures_you_control(q, source, affected, so_far) && so_far.colors.is_empty()
}

/// "Other permanents you control" (CR 613.1f, layer 6): every permanent under the source's controller's control but the source
/// itself, of any type, by control and not ownership, read through the view (`LayerQuery::controller`, CR 613.1b). A Realm
/// Reborn and Lecture Hall use it as `StaticDef::affects`.
pub fn other_permanents_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    affected != source && q.controller(affected) == q.controller(source)
}

/// "This creature ... as long as it's attacking" (CR 506.4, 604.1, 613.1f) as `StaticDef::affects`: the source itself while it is
/// among the attackers, re-asked on every pass, so it gains what the ability gives from the declaration of attackers and loses it
/// when removed from combat or when combat ends. Kitesail Corsair (flying) and Soltari Lancer (first strike) print it.
pub fn itself_while_attacking(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && q.state().attackers.iter().any(|a| a.id == source)
}

/// "Face-down creatures you don't control" (CR 708.5) as `PlayRule::LookAtFaceDown`'s predicate: any other player's, asked of each
/// face-down permanent as it is now, so one turned face down later is seen too. Keeper of the Lens and Lumbering Laundry print it.
pub fn creature_you_dont_control(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.state().obj(id).controller != asker.controller && q.chars(id).is(CardType::Creature)
}

/// "You may activate equip abilities any time you could cast an instant" (CR 702.6a, 602.5d) as a `CardDef::instant_activation`
/// entry: the ability `index` of `source` is an equip ability, on any permanent, and the one activating it is this rule's
/// controller. Leonin Shikari prints it; Forge Anew does for its controller's own turns.
pub fn equip_ability_you_activate(q: &dyn Query, asker: &Asker, source: ObjectId, index: u8, activator: PlayerId) -> bool {
    activator == asker.controller
        && q.chars(source).abilities().nth(index as usize).is_some_and(|a| q.activated_ability(a).is_some_and(|d| d.equip))
}

/// "Each other creature you control with a +1/+1 counter on it" (CR 122.1, 613.1f) as `StaticDef::affects`:
/// `your_creatures_with_plus_one_counters` except the source. Exava, Rakdos Blood Witch and Gallia, the Merrymaker print it, for haste.
pub fn your_other_creatures_with_plus_one_counters(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    affected != source && your_creatures_with_plus_one_counters(q, source, affected, so_far)
}

/// "Attacking creatures you control" (CR 506.4, 613.1f): re-asked on every pass, so a creature put onto the battlefield
/// attacking has what it gives and one removed from combat, or combat ending, loses it. Bow of Nylea and Raphael, the
/// Nightwatcher use it as `StaticDef::affects`.
pub fn attacking_creatures_you_control(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let state = view.state();
    so_far.is(CardType::Creature)
        && state.obj(affected).controller == state.obj(source).controller
        && state.attackers.iter().any(|a| a.id == affected)
}

/// "Attacking creatures" (CR 506.4, 613.4c): every creature that is attacking, whoever controls it, re-asked on every pass as
/// `attacking_creatures_you_control` is. Mightstone, Weakstone and Raph's Bravado (during your turn) use it as `StaticDef::affects`.
pub fn attacking_creatures(q: &dyn LayerQuery, _: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Creature) && q.state().attackers.iter().any(|a| a.id == affected)
}

/// "Creatures attacking your opponents", "each creature that's attacking one of your opponents" (CR 506.4, 508.5, 613.1f) as
/// `StaticDef::affects`: a creature, whoever controls it, attacking a player who is an opponent of the source's controller
/// (`combat::attacking_one_of_your_opponents`: not a planeswalker, not a battle and not you). Re-asked on every pass, so a creature put
/// onto the battlefield attacking has what it gives and one removed from combat loses it. Oviya, Automech Artisan (trample) and
/// Blast-Furnace Hellkite (double strike) print it.
pub fn creatures_attacking_your_opponents(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Creature) && crate::combat::attacking_one_of_your_opponents(q.state(), q.controller(source), affected)
}

/// "Creatures you control" while "you control a [land type]" (CR 613.1f) as `StaticDef::affects`, `SUBTYPE` a `Subtype` as `u16`
/// (`lands::sub`), for a card whose static ability functions only from its owner's graveyard (CR 113.6b, 604.1). A card in a
/// graveyard has no controller, so "you" is its owner (CR 109.5, 108.4a) - never the affected creature's controller: a creature
/// that owner controls, while that owner controls a permanent of the subtype as the earlier layers made it. The subtype is read
/// through the words of the source's text (CR 612.2). The Judgment Incarnations print it: Anger (Mountain) and Wonder (Island),
/// and Valor (Plains), Filth (Swamp) and Brawn (Forest).
pub fn your_creatures_while_you_control_subtype<const SUBTYPE: u16>(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let state = q.state();
    let you = state.obj(source).owner;
    if !so_far.is(CardType::Creature) || state.obj(affected).controller != you {
        return false;
    }
    let word = q.words(source).subtype(crate::lands::printed(SUBTYPE));
    state.battlefield().iter().any(|&id| state.obj(id).controller == you && q.chars(id).has_subtype(word))
}

/// "Attacking [subtype]s you control" (CR 506.4, 613.1f) as `StaticDef::affects`, `SUBTYPE` a `Subtype` as `u16` (`lands::sub`): an
/// attacking creature of the source's controller that is that creature type as the earlier layers made it, the type read
/// through the words of the source's text (CR 612.2). Dark Leo & Shredder (Ninjas) and Crossway Troublemakers (Vampires) print it.
pub fn attacking_of_subtype_you_control<const SUBTYPE: u16>(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    attacking_creatures_you_control(view, source, affected, so_far) && your_of_subtype::<SUBTYPE>(view, source, affected, so_far)
}

/// "Attacking creatures you control get +1/+0." (CR 613.4c, layer 7c): Goblin Oriflamme and Orcish Oriflamme print it.
pub const ATTACKING_CREATURES_YOU_CONTROL_GET_PLUS_ONE_POWER: StaticDef =
    static_ability(Layer::PtModify, attacking_creatures_you_control, plus_pt::<1, 0>, "Attacking creatures you control get +1/+0.");

/// "Creatures" / "all creatures" (CR 613.1f): every creature on the battlefield, whoever controls it, judged on what the
/// earlier layers made the object. Intruder Alarm and Lavaleaper ("All creatures have haste") use it as
/// `StaticDef::affects`.
pub fn all_creatures(_: &dyn LayerQuery, _: ObjectId, _: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Creature)
}

/// "Creatures with flying" (CR 702.9a, 613.1f): every creature that has flying as the earlier layers left it, whoever controls
/// it. Crosswinds, Serra Aviary and Gravitational Shift use it as `StaticDef::affects` in layer 7c, after every keyword is given
/// or taken in layer 6.
pub fn creatures_with_flying(_: &dyn LayerQuery, _: ObjectId, _: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Creature) && so_far.has(Keyword::Flying)
}

/// "Other creatures you control with flying" (CR 702.9a, 613.1f, 613.8a) as `StaticDef::affects`: flying as the layers and the
/// entries applied so far leave the creature, so one that gains flying in layer 6 is taken in and one that loses it is not; the
/// source's own flying never takes in the source. Sephara, Sky's Blade (layer 6), Empyrean Eagle and Sprite Noble (layer 7c)
/// print it.
pub fn other_creatures_you_control_with_flying(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    other_creatures_you_control(view, source, affected, so_far) && so_far.has(Keyword::Flying)
}

/// "Creatures without flying" (CR 702.9a, 613.1f): the creatures `creatures_with_flying` does not take, judged the same way.
/// Gravitational Shift (layer 7c) and Chaosphere (layer 6) use it as `StaticDef::affects`.
pub fn creatures_without_flying(_: &dyn LayerQuery, _: ObjectId, _: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Creature) && !so_far.has(Keyword::Flying)
}

/// "Nonartifact creatures" (CR 205.2, 613.1d): every creature that is not an artifact as the earlier layers made it, whoever
/// controls it. The Flesh Is Weak and Common Cause use it as `StaticDef::affects`.
pub fn nonartifact_creatures(_: &dyn LayerQuery, _: ObjectId, _: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Creature) && !so_far.is(CardType::Artifact)
}

/// "All artifacts" (CR 613.1f): every artifact on the battlefield, whoever controls it, judged on what the earlier layers made it.
/// Energy Flux and Hanna's Custody use it as `StaticDef::affects`.
pub fn all_artifacts(_: &dyn LayerQuery, _: ObjectId, _: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Artifact)
}

/// "Other enchantments you control" (CR 613.1f, layer 6): an enchantment as the earlier layers made it, under the source's
/// controller's control (by control, not ownership), other than the source itself. Sterling Grove and Greater Auramancy use it as
/// `StaticDef::affects`.
pub fn other_enchantments_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Enchantment) && other_permanents_you_control(q, source, affected, so_far)
}

/// "Planeswalkers you control" (CR 613.1f, layer 6): every planeswalker under the source's controller's control, judged on what
/// the earlier layers made it, and by control, not ownership. Avatar of Burgeoning Echoes and Way of the Pyromancer use it as
/// `StaticDef::affects`.
pub fn your_planeswalkers(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let s = q.state();
    so_far.is(CardType::Planeswalker) && s.obj(affected).controller == s.obj(source).controller
}

/// "Artifacts you control" (CR 613.1f, layer 6): every artifact under the source's controller's control, judged on what the
/// earlier layers made it - an artifact only because of another effect counts - and by control, not ownership. Mm'menon, the
/// Right Hand, Ragost, Deft Gastronaut (in layer 4 too) and Food Fight use it as `StaticDef::affects`.
pub fn your_artifacts(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let s = q.state();
    so_far.is(CardType::Artifact) && s.obj(affected).controller == s.obj(source).controller
}

/// "Lands you control" (CR 613.1f, layer 6): every land under the source's controller's control, judged on what the earlier
/// layers made it, and by control, not ownership. The emblem of Nissa, Who Shakes the World and Resonating Lute use it as
/// `StaticDef::affects`.
pub fn your_lands(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let s = q.state();
    so_far.is(CardType::Land) && s.obj(affected).controller == s.obj(source).controller
}

/// "Creature tokens you control" (CR 111.1, 613.1f): a creature under the source's controller's control, as the earlier
/// layers made it, that is a token. Teysa Karlov, Caretaker's Talent (at level 3) and Gideon's Memorial use it as
/// `StaticDef::affects`.
pub fn your_creature_tokens(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    q.state().obj(affected).token && your_creatures(q, source, affected, so_far)
}

/// "Creature tokens" (CR 111.1, 613.4c): every creature, as the earlier layers made it, that is a token, whoever controls it. A
/// nontoken creature that copies a token is no token. Illness in the Ranks, Virulent Plague and Leyline of the Meek use it as
/// `StaticDef::affects`.
pub fn creature_tokens(q: &dyn LayerQuery, _: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Creature) && q.state().obj(affected).token
}

/// "Nontoken creatures you control" (CR 111.1, 613.1f): `your_creatures` that are not tokens, the source among them if it is one,
/// as the earlier layers made them. Always Watching, Rhythm of the Wild and Ghired, Mirror of the Wilds use it as
/// `StaticDef::affects`.
pub fn nontoken_creatures_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    !q.state().obj(affected).token && your_creatures(q, source, affected, so_far)
}

/// "Other nontoken creatures you control" / "each other nontoken creature you control" (CR 111.1, 613.1f):
/// `nontoken_creatures_you_control` except the source. Isilu, Carrier of Twilight and Cayth, Famed Mechanist use it as
/// `StaticDef::affects`.
pub fn other_nontoken_creatures_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    affected != source && nontoken_creatures_you_control(q, source, affected, so_far)
}

/// `your_spells_of_types::<ANY_SPELL>`: every spell, whatever its card types (Hexing Squelcher).
pub const ANY_SPELL: u16 = 0;

/// `your_spells_of_types::<INSTANT_OR_SORCERY>`: "instant and sorcery spells you control" (Sphinx of the Final Word, Samut, Tyrant of
/// Naktamun, Heartflame Duelist).
pub const INSTANT_OR_SORCERY: u16 = TypeSet::of(&[CardType::Instant, CardType::Sorcery]).0;

/// "[Creature / Instant and sorcery / No qualifier] spells you control" (CR 113.6, 601.2i, layer 6) as the `StaticDef::affects` of a
/// static ability declared `.everywhere()`: a spell on the stack (an ability on the stack has no card types) controlled by the
/// source's controller that has one of the card types in `TYPES`, a bitset of `CardType as u16` positions (`TypeSet.0`), judged on
/// what the earlier layers made it; `TYPES` of 0 is every spell. Frenzied Baloth (creature spells), Hexing Squelcher (spells) and
/// Sphinx of the Final Word and Samut, Tyrant of Naktamun (instant and sorcery spells) print it before "can't be countered".
pub fn your_spells_of_types<const TYPES: u16>(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let o = q.state().obj(affected);
    let of_a_type = if TYPES == 0 { so_far.types != TypeSet::NONE } else { so_far.types.0 & TYPES != 0 };
    o.zone.kind() == ZoneKind::Stack && of_a_type && o.controller == q.state().obj(source).controller
}

/// "Spells ..." (CR 113.6, layer 6) as the `StaticDef::affects` of a static ability declared `.everywhere()`: every spell on
/// the stack, whoever controls it (an ability on the stack has no card types). Lier, Disciple of the Drowned and Spider-Punk
/// print it before "can't be countered".
pub fn spells(q: &dyn LayerQuery, _: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    q.state().obj(affected).zone.kind() == ZoneKind::Stack && so_far.types != TypeSet::NONE
}

/// A static ability that affects only the object that has it (CR 604.1: "this creature", "this land", "this token") as its
/// `StaticDef::affects`. Anje's Ravager, Emrakul, the Aeons Torn, Multiversal Passage, Roaming Throne, Territorial Kavu and
/// the Construct token use it.
pub fn itself(_: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected
}

/// "[This permanent] gets -X/-X, where X is your life total" (CR 613.4c, layer 7c, 604.1): a layer-7c modification the source applies
/// to itself, with "your" the controller of the source as the layers are asked again (X follows life as it changes, CR 611.3a).
/// Its printed P/T is the base that the subtraction reduces; a negative life total makes X 0 (CR 107.1b, as Death's Shadow's ruling
/// has it), so it never grows past its printed P/T. The `StaticDef::apply` of
/// `static_ability(Layer::PtModify, itself, ..)`. Death's Shadow and The Last Ride print it.
pub fn minus_x_x_where_x_is_your_life_total(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let state = q.state();
    let x = state.player(state.obj(source).controller).life.max(0);
    chars.power = chars.power.map(|v| v - x);
    chars.toughness = chars.toughness.map(|v| v - x);
}

/// "As long as your life total is less than or equal to half your starting life total, [this creature] has ..." (CR 604.2,
/// 613.1f) as `StaticDef::affects`: only the source itself, while its controller's life total is at most half the one they started
/// with (CR 103.4). Asked again whenever characteristics are computed, so it turns on and off with the life total. Bhaal, Lord of
/// Murder and Myrkul, Lord of Bones print it.
pub fn itself_at_most_half_starting_life(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    let player = q.state().player(q.controller(source));
    source == affected && player.life as i64 * 2 <= player.starting_life as i64
}

/// How far a source's controller's life total is above the life total they started the game with (CR 103.4); negative below
/// it. Elenda, Saint of Dusk and Righteous Valkyrie ask it for "at least N more than your starting life total".
pub fn life_above_starting_life(q: &dyn LayerQuery, source: ObjectId) -> i32 {
    let state = q.state();
    player_life_above_starting_life(state, state.obj(source).controller)
}

/// The same for a named player, for a condition that is not a layer's (an activated ability's "Activate only if you have at least
/// N life more than your starting life total", CR 602.5b, which is asked of the game state when the ability is offered).
pub fn player_life_above_starting_life(state: &GameState, player: PlayerId) -> i32 {
    let player = state.player(player);
    player.life - player.starting_life
}

/// "... as long as you have `N` or more life" (CR 613.4c, 604.2) as a static ability's `StaticDef::affects`: only the source itself,
/// and only while its controller's life total is `N` or more, whatever the life total they started with (the 2024-11-08 rulings
/// of both cards). The layers ask again whenever characteristics are computed, so it turns on and off with the life total.
/// Angel of Vitality (+2/+2) and Twinblade Paladin (double strike) print it at 25.
pub fn itself_with_life_at_least<const N: i32>(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    let state = q.state();
    source == affected && state.player(state.obj(source).controller).life >= N
}

/// "Hellbent — As long as you have no cards in hand, this creature gets/has ..." (CR 402.1, 109.5, 613.1) as a static ability's
/// `StaticDef::affects`: only the source itself, and only while its controller's hand is empty. Demon's Jester, Gathan Raiders,
/// Cutthroat il-Dal, Rakdos Pit Dragon, Necromancer's Familiar and Gobhobbler Rats print it. The layers ask again whenever
/// characteristics are computed, so it turns on and off with the hand.
pub fn itself_while_no_cards_in_hand(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    let state = q.state();
    source == affected && state.hand_cards(state.obj(source).controller).next().is_none()
}

/// "As long as you have at least 7 life more than your starting life total, creatures you control get +N/+N" as a static ability's
/// `StaticDef::affects` (CR 604.2, 611.3a, 103.4): creatures under the source's controller's control, while their life total is 7 or
/// more above the one they started with. Leyline of Hope and Righteous Valkyrie print it.
pub fn your_creatures_while_seven_above_starting_life(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    life_above_starting_life(q, source) >= 7 && your_creatures(q, source, affected, so_far)
}

/// "... as long as you gained life this turn" (CR 611.3a, 119.3) as a static ability's `StaticDef::affects`: only the source itself,
/// and only while its controller has gained life this turn. The layers ask again whenever characteristics are computed, so it
/// turns on with the gain and off as the turn ends. Ulna Alley Shopkeep and Tenured Concocter print it.
pub fn itself_while_you_gained_life(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && q.history().life_gained(q.state().obj(source).controller) > 0
}

/// "As long as this creature is monstrous" (CR 701.37b, 611.3a) as a static ability's `StaticDef::affects`: only the source
/// itself, and only while its monstrous mark is on the object. The mark goes with the object when it leaves the battlefield
/// (CR 400.7), and a token copy of the creature has none (CR 701.37b: the copy isn't monstrous). Chillerpillar and Sinuous
/// Vermin print it.
pub fn itself_while_monstrous(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && q.state().obj(source).marks.monstrous
}

/// "As long as you've completed a dungeon" (CR 309.7, 611.3a) as a static ability's condition: whether the controller of `source`
/// has completed one this game, before the permanent arrived too. Nadaar, Selfless Paladin, Cloister Gargoyle and Precipitous
/// Drop print it, each of its own creatures.
pub fn you_have_completed_a_dungeon(q: &dyn LayerQuery, source: ObjectId) -> bool {
    q.history().any(EventQuery::kind(EventMask::DUNGEON_COMPLETED).player(q.controller(source)))
}

/// "... as long as you've drawn two or more cards this turn" (CR 611.3a) as a static ability's `StaticDef::affects`: only the source
/// itself, and only while its controller has drawn two or more cards this turn. The layers ask again whenever characteristics are
/// computed, so it turns on with the second draw and off as the turn ends. Foggy Swamp Hunters and June, Bounty Hunter print it.
pub fn itself_while_you_drew_two_or_more(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && q.history().drawn(q.state().obj(source).controller) >= 2
}

/// "As long as another creature entered the battlefield under your control this turn" (CR 611.3a, 603.6a) as a static ability's
/// `StaticDef::affects`: only the source itself, and only while a creature other than it entered under its controller's control this
/// turn (`another_creature_entered_under_control_this_turn`), asked again whenever the layers apply. Bristlebane Outrider and
/// Saddled Rimestag print it.
pub fn itself_while_another_creature_entered_this_turn(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && crate::history::another_creature_entered_under_control_this_turn(view.history(), view.state().obj(source).controller, source)
}

/// "... as long as you've committed a crime this turn" (CR 611.3a, 700.13) as a static ability's `StaticDef::affects`: only the
/// source itself, and only while its controller has committed a crime this turn. The layers ask again whenever characteristics are
/// computed, so it turns on with the crime and off as the turn ends. Nimble Brigand and Slickshot Vault-Buster print it.
pub fn itself_while_you_committed_a_crime(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && crate::history::committed_a_crime_this_turn(q.history(), q.state().obj(source).controller)
}

/// "Delirium - This creature gets/has ... as long as there are four or more card types among cards in your graveyard"
/// (CR 207.2c, 604.1, 611.3a) as a static ability's `StaticDef::affects`: only the source itself, and only while four or more
/// card types are among the cards in its controller's graveyard, each judged as the layers make it (the types are asked
/// again whenever characteristics are computed). Dragon's Rage Channeler and Wildfire Wickerfolk use it; a spell or an
/// ability asked at a `Query` uses `cantrip_mechanics::delirium`.
pub fn itself_with_delirium(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && delirium(q, source)
}

/// "During your turn, this creature has [keyword]" (CR 604.1, 613.1f) as a static ability's `StaticDef::affects`: only the
/// source itself, and only while its controller is the active player (CR 102.1), asked again whenever characteristics are
/// computed. Razorkin Needlehead, Skilled Battlecarver and Thrun, Breaker of Silence use it.
pub fn itself_during_your_turn(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && q.state().turn.active == q.state().obj(source).controller
}

/// Threshold's "as long as there are seven or more cards in your graveyard" (CR 207.2c,
/// 604.1), affecting only itself. Decaying Soil and Void Extrapolator print it.
pub fn itself_with_threshold(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && source_has_threshold(q, source)
}

/// Whether seven or more cards are in the graveyard of `source`'s controller (CR 207.2c), each asked again whenever
/// characteristics are computed: the condition of a threshold static that affects more than the source itself (Mindwhisker).
pub fn source_has_threshold(q: &dyn LayerQuery, source: ObjectId) -> bool {
    let state = q.state();
    state.graveyard_cards(state.obj(source).controller).count() >= 7
}

/// "Enchanted creature ... as long as there are seven or more cards in your graveyard" (CR 207.2c, 604.1, 613.1f): the creature the
/// source is attached to, while the source's controller has threshold. Aboshan's Desire, Kamahl's Desire and Patriarch's Desire print it.
pub fn attached_creature_with_threshold(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    crate::attach::attached_object(q, source, affected, so_far) && source_has_threshold(q, source)
}

/// "[It] is black" (CR 105.3, layer 5): the object is black and no other colour, read through the source's own text (CR 612).
/// Eaten by Piranhas' "Enchanted creature is black" and the Possessed creatures' "this creature ... is black" print it.
pub fn is_black(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    chars.colors = view.words(source).colors(ColorSet::of(Color::Black));
}

/// "Descend N - This creature has/gets ... as long as there are N or more permanent cards in your graveyard" (CR 207.2c, 604.1,
/// 611.3a) as a static ability's `StaticDef::affects`: only the source itself, and only while its controller's graveyard holds N or
/// more permanent cards (CR 110.4a; never tokens), each judged as the layers make it, asked again whenever characteristics are
/// computed. Waterlogged Hulk's back face (8), Frilled Cave-Wurm and Didact Echo (4) print it; a spell or an ability asked at a
/// `Query` uses `targets::you_have_permanent_cards_in_graveyard`.
pub fn itself_with_permanent_cards_in_your_graveyard<const N: usize>(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && permanent_cards_in_your_graveyard(q, source) >= N
}

/// The number of permanent cards (CR 110.4a; never tokens) in the graveyard of `source`'s controller, each judged as the layers make
/// it: the layers variant of `targets::permanent_cards_in_graveyard`, for the statics that count them. Neo Exdeath's power and Song of
/// Stupefaction's -X/-0 use it, as do the descend statics.
pub fn permanent_cards_in_your_graveyard(q: &dyn LayerQuery, source: ObjectId) -> usize {
    let state = q.state();
    state.graveyard_cards(state.obj(source).controller).filter(|&card| crate::targets::is_permanent_card(&q.chars(card))).count()
}

/// The number of cards of a card type in the graveyard of `source`'s controller (never tokens, CR 111.7), each judged as the layers
/// make it, for the statics that count "<type> cards in your graveyard". Elvish Reclaimer, Fiend Artisan, Killmonger, Scourge of
/// Wakanda, Knight of the Reliquary and Undercover Skrull use it.
pub fn card_type_cards_in_your_graveyard(q: &dyn LayerQuery, source: ObjectId, card_type: CardType) -> usize {
    let state = q.state();
    state.graveyard_cards(state.obj(source).controller).filter(|&card| q.chars(card).is(card_type)).count()
}

/// "As long as there are two or more creature cards in your graveyard" (CR 604.1, 611.3a) as a static ability's `StaticDef::affects`:
/// only the source itself, and only while its controller's graveyard holds two or more creature cards (never tokens), each judged as
/// the layers make it, asked again whenever characteristics are computed. Undercover Skrull and Killmonger, Scourge of Wakanda use it.
pub fn itself_with_two_creature_cards_in_your_graveyard(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && card_type_cards_in_your_graveyard(q, source, CardType::Creature) >= 2
}

/// "As long as there's a Lesson card in your graveyard" (CR 205.3k, 604.1, 611.3a) as a static ability's `StaticDef::affects`: only
/// the source itself, and only while its controller's graveyard holds a Lesson card (never a token, nor a card in an opponent's
/// graveyard), each judged as the layers make it, asked again whenever characteristics are computed. First-Time Flyer and Fire Nation
/// Cadets use it.
pub fn itself_with_a_lesson_in_your_graveyard(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    let state = q.state();
    source == affected && state.graveyard_cards(state.obj(source).controller).any(|card| q.chars(card).has_subtype(Subtype::Lesson))
}

/// "This creature gets +1/+1 for each <card type> card in your graveyard" (CR 613.4c, layer 7c) as a static ability's `StaticDef::apply`,
/// `TYPE` a `CardType` as `u8`: "your" is its controller's, and the count is taken whenever characteristics are computed. Fiend
/// Artisan and Wight of the Reliquary (creature cards) and Knight of the Reliquary (land cards) print it.
pub fn plus_one_per_card_type_in_your_graveyard<const TYPE: u8>(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let Some(&card_type) = CardType::ALL.iter().find(|&&t| t as u8 == TYPE) else { return };
    let n = card_type_cards_in_your_graveyard(view, source, card_type) as i32;
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

/// "This creature gets -1/-1 for each card in your hand" (CR 613.4c, layer 7c) as a static ability's `StaticDef::apply`: "your" is
/// its controller's, and the count is taken whenever characteristics are computed, so it follows the hand as it changes. Stingerback
/// Terror and Geralf's Masterpiece print it.
pub fn minus_one_minus_one_per_card_in_your_hand(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let state = view.state();
    let n = state.hand_cards(state.obj(source).controller).count() as i32;
    chars.power = chars.power.map(|v| v - n);
    chars.toughness = chars.toughness.map(|v| v - n);
}

/// "... attacks each combat if able" (CR 508.1d, layer 6) as a static ability's `StaticDef::apply`: one more requirement to attack
/// (`Chars::must_attack`), an ability of the creature it is applied to. Another permanent's "enchanted creature attacks each combat
/// if able" gives no ability: it is a `CardDef::attack_requirements` entry (CR 613.11). Akoum Firebird, Alpine Guide, Anje's Ravager, Dragon's Rage Channeler (with delirium), Xantcha, Sleeper Agent and The Void, the
/// token The Sentry, Golden Guardian gives, print it.
pub fn attacks_each_combat_if_able(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.must_attack += 1;
}

/// "... is all creature types" (CR 205.3m, 613.1d, layer 4) as a static ability's `StaticDef::apply`: every creature type in
/// addition to the types it has; the core keeps them only on a creature or a Kindred (CR 205.3d). "All creature types" names
/// no creature type, so no text-changing effect changes it (CR 612.2). Undercover Skrull and Stalactite Dagger print it.
pub fn all_creature_types(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.subtypes = chars.subtypes.union(SubtypeSet::CREATURE_TYPES);
}

/// "... has haste" (CR 702.10, layer 6) as a static ability's `StaticDef::apply`. Anger, Samut, Lavaspur Boots, Skateboard,
/// dash's haste and blitz's print it.
pub fn have_haste(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Haste);
}

/// "... has [an ability]" (CR 613.1f, layer 6) as a static ability's `StaticDef::apply`: the ability at `INDEX` of the card's
/// `delayed` list, given to the permanent in the first free slot. The card is the one the static ability is printed on as the
/// source has it now (`LayerQuery::text_of`): a permanent that copies the card has it too (CR 707.2), and so does a merged
/// permanent with the card under another (CR 702.140e), whose characteristics are its top card's. A station card's
/// striations (`station::has`) and Fire Nation Cadets' conditional firebending 2 print it, and blitz's
/// draw (`blitz::HASTE_AND_DRAW`).
pub fn has_delayed_ability<const INDEX: u8>(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let card = view.text_of(source);
    if let Some(slot) = chars.abilities.iter().position(|a| a.is_none()) {
        chars.abilities[slot] = Some(AbilityRef::delayed(card, INDEX));
    }
}

/// "... is a [subtype] in addition to its other types" (layer 4) as a static ability's `StaticDef::apply`, `SUBTYPE` a
/// `Subtype` as `u16` (`lands::sub`). The subtype is a word of the source's text (CR 612.2). Astrologian's Planisphere
/// (Wizard), Dark Knight's Greatsword (Knight), Samurai's Katana (Samurai) and Laughing Jasper Flint (Mercenary) print it, and with an artifact type,
/// which no text-changing effect changes, Ragost, Deft Gastronaut (Food), Dan Lewis (Equipment) and Senator Peacock (Clue).
pub fn also_a<const SUBTYPE: u16>(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    if let Some(word) = subtype_word(view, source, SUBTYPE) {
        chars.subtypes = chars.subtypes.with(word);
    }
}

/// "... is a [subtype] creature in addition to its other types" (CR 205.1b, 613.1d, layer 4) as a static ability's `apply`, `SUBTYPE` a
/// `Subtype` as `u16` (`lands::sub`): `creature_too` and `also_a` in one, for the one effect's layer-4 part (a continuing part can only
/// follow in a later layer, CR 613.6). Every type and subtype it had is kept; the subtype is a word of the source's text (CR 612.2).
/// Puppet Crafting (Construct), Zoetic Glyph (Golem) and the solved Case of the Gorgon's Kiss (Gorgon) print it with their base power
/// and toughness.
pub fn also_a_creature_and_a<const SUBTYPE: u16>(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    creature_too(view, source, chars);
    also_a::<SUBTYPE>(view, source, chars);
}

/// "... is a [subtype]" with no "in addition" (CR 205.1a, 613.1d, layer 4) as a static ability's `StaticDef::apply`, `SUBTYPE` a
/// `Subtype` as `u16` (`lands::sub`): its creature types become that one alone (a changeling's every creature type is
/// overwritten); its card types, supertypes, colors and other subtypes stay. The subtype is a word of the source's text (CR 612.2).
/// Lignify (Treefolk), Noggle the Mind (Noggle), De-Evolve (Salamander), Retro Mutation (Turtle) and Honest Work (Citizen)
/// print it.
pub fn creature_type_alone<const SUBTYPE: u16>(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    if let Some(word) = subtype_word(view, source, SUBTYPE) {
        let kept = chars.subtypes.iter().filter(|t| !t.is_creature_type()).fold(SubtypeSet::NONE, SubtypeSet::with);
        chars.subtypes = kept.with(word);
    }
}

/// "... is colorless" / "... are colorless" (CR 105.2c, 613.1e, layer 5) as a static ability's `StaticDef::apply`: it has no color. Noggle the Mind,
/// Mycosynth Lattice and Imprisoned in the Moon print it.
pub fn colorless(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.colors = ColorSet::NONE;
}

/// "... is all colors" (CR 105.2, 613.1e, layer 5) as a static ability's `StaticDef::apply`: white, blue, black, red and green,
/// whatever it was. "All colors" names no color, so no text-changing effect rewrites it. Leyline of the Guildpact prints it of
/// other permanents; Transguild Courier, Sphinx of the Guildpact and O-Kagachi Made Manifest of themselves, as a
/// characteristic-defining ability (CR 604.3), which works in every zone.
pub fn all_colors(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.colors = ColorSet(0x1f);
}

/// "... is a [subtype] creature" with nothing else (CR 205.1a, 613.1d, layer 4) as a static ability's `StaticDef::apply`, `SUBTYPE` a
/// `Subtype` as `u16` (`lands::sub`): its card types are replaced by creature alone and its subtypes by that one creature type (the
/// subtypes of the card types it loses go with them); its supertypes stay. The subtype is a word of the source's text (CR 612.2).
/// Eaten by Piranhas (Skeleton), Kenrith's Transformation (Elk), Witness Protection (Citizen) and Kaito, Bane of Nightmares (Ninja)
/// print it.
pub fn creature_of_subtype_alone<const SUBTYPE: u16>(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    chars.types = TypeSet::of(&[CardType::Creature]);
    chars.subtypes = subtype_word(view, source, SUBTYPE).map_or(SubtypeSet::NONE, |word| SubtypeSet::of(&[word]));
}

/// "... is a [subtype] artifact ... and loses all other card types" (CR 205.1a, 613.1d, layer 4) as a static ability's
/// `StaticDef::apply`, `SUBTYPE` a `Subtype` as `u16` (`lands::sub`): its card types become artifact alone and its subtypes that
/// one artifact type alone (the subtypes of the types it lost go with them, and any other artifact type, Equipment say, is
/// replaced); its supertypes stay. The subtype is a word of the source's text (CR 612.2). Swift Reconfiguration (Vehicle) and
/// Sugar Coat (Food) print it.
pub fn artifact_of_subtype_alone<const SUBTYPE: u16>(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    chars.types = TypeSet::of(&[CardType::Artifact]);
    chars.subtypes = subtype_word(view, source, SUBTYPE).map_or(SubtypeSet::NONE, |word| SubtypeSet::of(&[word]));
}

/// The subtype a `Subtype as u16` number names, as `source`'s text has that word now (CR 612.2); `None` for a number that
/// names no subtype. `also_a`, `your_of_subtype` and `other_of_subtype_you_control` read their `SUBTYPE` through it.
pub(crate) fn subtype_word(view: &dyn LayerQuery, source: ObjectId, n: u16) -> Option<Subtype> {
    Subtype::ALL.into_iter().find(|&s| s as u16 == n).map(|printed| view.words(source).subtype(printed))
}

/// "This creature gets +1/+1 for each [subtype] your opponents control" (CR 613.4c, layer 7c), `SUBTYPE` a `Subtype` as `u16`: the
/// lands of that type, the type a word of the source's own text (CR 612.2), that its controller's opponents control. Crusading Knight
/// (Swamp) and Marauding Knight (Plains) print it.
pub fn plus_one_for_each_subtype_your_opponents_control<const SUBTYPE: u16>(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let Some(subtype) = subtype_word(view, source, SUBTYPE) else { return };
    let state = view.state();
    let controller = state.obj(source).controller;
    let n = state
        .battlefield()
        .iter()
        .filter(|&&id| state.opponents(controller).any(|opponent| opponent == view.controller(id)) && view.chars(id).has_subtype(subtype))
        .count() as i32;
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

/// "[Color] creatures" (CR 613.1f, layer 6/7): every creature, under either controller, that is the color `C` (a `Color` as `u8`)
/// as the earlier layers made it, the color read through the words of the source's text (CR 612.2). Crusade (white) and
/// Gauntlet of Might (red) print it.
pub fn creatures_of_color<const C: u8>(q: &dyn LayerQuery, source: ObjectId, _: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Creature) && so_far.colors.has(q.words(source).color(Color::ALL[C as usize]))
}

/// "Other [color] creatures you control" (CR 613.1f): `creatures_of_color` under the source's controller's control, without the
/// source itself. Wilt-Leaf Liege (green, white) and Balefire Liege (red, white) use it as `StaticDef::affects`.
pub fn other_creatures_of_color_you_control<const C: u8>(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    other_creatures_you_control(q, source, affected, so_far) && creatures_of_color::<C>(q, source, affected, so_far)
}

/// "As long as you control a [color] creature, this creature has ..." (CR 604.1, 613.1f) as `StaticDef::affects`: only the source
/// itself, and only while its controller controls one of the `creatures_of_color` (the source counts if it is one). An opponent's
/// creature is not one "you control". Rattleblaze Scarecrow (black, red) and Wingrattle Scarecrow (blue, black) print it.
pub fn itself_while_you_control_a_creature_of_color<const C: u8>(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    affected == source
        && q.state().battlefield().iter().any(|&id| q.controller(id) == q.controller(source) && creatures_of_color::<C>(q, source, id, &q.chars(id)))
}

/// "All [subtype]s" (CR 613.1f): every permanent, under either controller, that is the subtype `SUBTYPE` (a `Subtype` as `u16`,
/// `lands::sub`) as the earlier layers made it, the type read through the words of the source's text (CR 612.2). Living Lands
/// (Forests) and Kormus Bell (Swamps) print it.
pub fn all_of_subtype<const SUBTYPE: u16>(q: &dyn LayerQuery, source: ObjectId, _: ObjectId, so_far: &Chars) -> bool {
    subtype_word(q, source, SUBTYPE).is_some_and(|word| so_far.has_subtype(word))
}

/// "Other [subtype]s" (CR 613.1f): all other permanents of the text's type, under either controller.
/// Goblin King, Lord of Atlantis and Zombie Master name Goblin, Merfolk and Zombie respectively.
pub fn other_of_subtype<const SUBTYPE: u16>(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    affected != source && subtype_word(q, source, SUBTYPE).is_some_and(|word| so_far.has_subtype(word))
}

/// Grant the landwalk named in the source's text (CR 702.14, 612.2).
/// Goblin King, Lord of Atlantis and Zombie Master name Mountain, Island and Swamp respectively.
pub fn have_landwalk<const SUBTYPE: u16>(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    if let Some(walk) = subtype_word(q, source, SUBTYPE).and_then(Keyword::landwalk) {
        chars.keywords = chars.keywords.with(walk);
    }
}

/// "[Subtype]s you control" (CR 613.1f, layer 6) as `StaticDef::affects`, `SUBTYPE` a `Subtype` as `u16` (`lands::sub`): every
/// permanent under the source's controller's control that is that creature type as the earlier layers made it, the source
/// itself among them, the type read through the words of the source's text (CR 612.2). Corpses of the Lost (Skeletons),
/// Saheeli, Jewel of Avishkar (Thopters), Wren's Run Packmaster (Wolves) and Phyrexian Awakening, Sculpted Perfection and Tangled
/// Skyline (Phyrexians) print it.
pub fn your_of_subtype<const SUBTYPE: u16>(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    subtype_word(q, source, SUBTYPE).is_some_and(|word| so_far.has_subtype(word))
        && q.state().obj(affected).controller == q.state().obj(source).controller
}

/// "[Subtype] creatures you control" (CR 613.1f, layer 6/7): every creature under the source's controller's control that has the
/// subtype `SUBTYPE` (`lands::sub`) as the earlier layers made it, the type read through the words of the source's text
/// (CR 612.2). Battle Sliver, Predatory Sliver, Captain Kirk, Boldly Going (Spacecraft) and Depala, Pilot Exemplar (Vehicles) raise
/// their power and toughness, Spiteful Sliver, Lo and Li, Twin Tutors (Nobles) and Fortified Area (Walls) give them an ability.
pub fn your_creatures_of_subtype<const SUBTYPE: u16>(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Creature) && your_of_subtype::<SUBTYPE>(q, source, affected, so_far)
}

/// "All [subtype] creatures" (CR 613.1f, layer 6/7): every creature, under either controller, that has the subtype `SUBTYPE`
/// (`lands::sub`) as the earlier layers made it, the type read through the words of the source's text (CR 612.2). Psionic Sliver,
/// Fungus Sliver and Vampiric Sliver print it for Sliver creatures, and Thrull Champion for Thrulls.
pub fn all_creatures_of_subtype<const SUBTYPE: u16>(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Creature) && all_of_subtype::<SUBTYPE>(q, source, affected, so_far)
}

/// "[Subtype] spells" (CR 613.1f, 113.6): every spell on the stack, under either player's control, that has the subtype
/// `SUBTYPE` (`lands::sub`) as the earlier layers made it, the type read through the words of the source's text (CR 612.2).
/// Root Sliver prints "Sliver spells can't be countered." through it.
pub fn spells_of_subtype<const SUBTYPE: u16>(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    spells(q, source, affected, so_far) && all_of_subtype::<SUBTYPE>(q, source, affected, so_far)
}

/// "Mounts and Vehicles you control" (CR 613.1f, 205.3m, 301.7) as `StaticDef::affects`: every permanent under the source's controller's
/// control that the earlier layers made a Mount or a Vehicle, creature or not, the types read through the words of the source's text
/// (CR 612.2). Cloudspire Captain (+1/+1) and Kolodin, Triumph Caster (haste) print it.
pub fn mounts_and_vehicles_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let words = q.words(source);
    (so_far.has_subtype(words.subtype(Subtype::Mount)) || so_far.has_subtype(words.subtype(Subtype::Vehicle))) && q.controller(affected) == q.controller(source)
}

/// "Other [subtype]s you control" (CR 613.1f, layer 6): `your_of_subtype` without the source itself. Coppercoat Vanguard
/// (Humans), Lyra Dawnbringer (Angels) and Magda, Brazen Outlaw (Dwarves) print it.
pub fn other_of_subtype_you_control<const SUBTYPE: u16>(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    affected != source && your_of_subtype::<SUBTYPE>(q, source, affected, so_far)
}

/// "Other [subtype] creatures you control" (CR 613.1f, layer 6, 205.3m): `other_of_subtype_you_control` limited to permanents the
/// earlier layers made creatures, the subtype read through the words of the source's text (CR 612.2). Kobold Overlord, Kobold
/// Taskmaster and Kobold Drill Sergeant (Kobolds) and Dwynen, Gilt-Leaf Daen and Elvish Archdruid (Elves) print it.
pub fn other_creatures_of_subtype_you_control<const SUBTYPE: u16>(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Creature) && other_of_subtype_you_control::<SUBTYPE>(q, source, affected, so_far)
}

/// "Wolf or Werewolf" (CR 205.3m, 612.2): whether `chars`, as the earlier layers made them, has the creature type Wolf or the
/// creature type Werewolf, each read through the words of the source's text. The statics below read it as the layers are worked out;
/// `targets::is_wolf_or_werewolf` asks the same of a permanent as the finished layers made it.
pub fn wolf_or_werewolf(q: &dyn LayerQuery, source: ObjectId, chars: &Chars) -> bool {
    let words = q.words(source);
    chars.has_subtype(words.subtype(Subtype::Wolf)) || chars.has_subtype(words.subtype(Subtype::Werewolf))
}

/// "Wolves and Werewolves you control" (CR 613.1f, layer 6/7, 205.3m): every permanent under the source's controller's control
/// that is a Wolf or a Werewolf as the earlier layers made it (`wolf_or_werewolf`), the source among them; a Kindred permanent that
/// is no creature has a creature type too. Village Watch's Village Reavers gives them haste.
pub fn your_wolves_and_werewolves(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    wolf_or_werewolf(q, source, so_far) && q.state().obj(affected).controller == q.state().obj(source).controller
}

/// "Other Wolves and Werewolves you control" (CR 613.1f, layer 6/7): `your_wolves_and_werewolves` without the source itself.
/// Kessig Naturalist's Lord of the Ulvenwald (+1/+1) and Hound Tamer's Untamed Pup (trample) print it.
pub fn other_wolves_and_werewolves_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    affected != source && your_wolves_and_werewolves(q, source, affected, so_far)
}

/// "As long as you control another [subtype], this creature has ..." (CR 604.1, 613.1f) as `StaticDef::affects`, `SUBTYPE` a
/// `Subtype` as `u16` (`lands::sub`): only the source itself, and only while its controller controls another permanent with
/// that creature type, as the earlier layers made it, the type read through the words of the source's text (CR 612.2). Its own
/// type does not count, and an opponent's permanent is not one "you control". Dain's Company (lifelink, Dwarf) and Bolg's Company
/// (haste, Goblin) print it.
pub fn itself_while_you_control_another<const SUBTYPE: u16>(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    if affected != source {
        return false;
    }
    let Some(word) = subtype_word(view, source, SUBTYPE) else { return false };
    let state = view.state();
    let you = state.obj(source).controller;
    state.battlefield().iter().any(|&id| id != source && state.obj(id).controller == you && view.chars(id).has_subtype(word))
}

/// "If you control another colorless creature" / "unless you control another colorless creature" (CR 105.2c, 603.4), asked of
/// `asker.controller`: a creature under that player's control other than the source, colorless as the layers have it now. An
/// opponent's does not count. Dominator Drone, Reaver Drone and Dust Stalker print it.
pub fn you_control_another_colorless_creature(q: &dyn Query, asker: &Asker) -> bool {
    q.permanents_of(asker.controller).into_iter().any(|id| id != asker.source && q.chars(id).is(CardType::Creature) && q.chars(id).colors.is_empty())
}

/// "As long as you control a [subtype], this creature gets ..." (CR 604.1, 613.1f) as `StaticDef::affects`, `SUBTYPE` a
/// `Subtype` as `u16` (`lands::sub`): only the source itself, and only while its controller controls a permanent with that
/// subtype (the source counts), as the earlier layers made it, the subtype read through the words of the source's text
/// (CR 612.2). An opponent's permanent is not one "you control". Kird Ape (Forest) and Sedge Troll (Swamp) print it.
pub fn itself_while_you_control_a<const SUBTYPE: u16>(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    if affected != source {
        return false;
    }
    let Some(word) = subtype_word(view, source, SUBTYPE) else { return false };
    let state = view.state();
    let you = state.obj(source).controller;
    state.battlefield().iter().any(|&id| state.obj(id).controller == you && view.chars(id).has_subtype(word))
}

/// "As long as you control an artifact, this creature gets ..." (CR 604.1, 613.1f) as `StaticDef::affects`: only the source
/// itself, and only while its controller controls an artifact (the source counts if it is one), each judged as the earlier
/// layers made it and asked again whenever characteristics are computed. Cloudsculpt Technician, Gravblade Heavy and Goblin
/// Tomb Raider print it.
pub fn itself_while_you_control_an_artifact(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    affected == source && artifacts_you_control(view, source) > 0
}

/// "As long as you control a token, this creature gets ..." (CR 604.1, 111.1, 613.1f) as `StaticDef::affects`: only the source itself,
/// and only while its controller (as the control-changing effects of layer 2 leave it) controls a token, whatever the token is.
/// Druid of the Spade and Briarbridge Tracker print it.
pub fn itself_while_you_control_a_token(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    let you = q.controller(source);
    source == affected && q.state().battlefield().iter().any(|&id| q.state().obj(id).token && q.controller(id) == you)
}

/// Metalcraft (CR 207.2c) on a static ability, "as long as you control three or more artifacts, this creature gets ...": the
/// source itself, while its controller controls three or more artifacts as the earlier layers left them (CR 613.1f, 604.1).
/// Ardent Recruit, Carapace Forger, Chrome Steed, Ghalma's Warden and Razorfield Rhino print it with a +P/+T effect (`plus_pt`).
pub fn itself_with_metalcraft(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    affected == source && artifacts_you_control(view, source) >= 3
}

/// "If you control another [subtype]" / "as long as you control another [subtype]" (CR 603.4, 604.1) as a condition asked of the
/// ability's controller, `SUBTYPE` a `Subtype` as `u16` (`lands::sub`): another permanent than the source, under that player's
/// control, with that creature type as the layers have it now, read through the words of the source's text (CR 612.2); an
/// opponent's does not count. As an intervening "if" (`AbilityDef::condition`) it is asked as the ability would trigger and again as
/// it resolves. Dwynen's Elite (Elf), Human Torch (Hero) and Thranduil's Company (Elf) print it.
pub fn you_control_another<const SUBTYPE: u16>(q: &dyn Query, asker: &Asker) -> bool {
    let Some(word) = Subtype::ALL.into_iter().find(|&s| s as u16 == SUBTYPE).map(|printed| q.words(asker.source).subtype(printed)) else {
        return false;
    };
    q.permanents_of(asker.controller).into_iter().any(|id| id != asker.source && q.chars(id).has_subtype(word))
}

/// "If you control a [subtype]" / "while you control a [subtype]" as a condition asked of `asker.controller`, `SUBTYPE` a
/// `Subtype` as `u16` (`lands::sub`): a permanent under that player's control with that subtype as the layers have it now (the
/// source counts), read through the words of the source's text (CR 612.2); an opponent's does not count, and neither does one
/// that is not on the battlefield. It is asked once, when the caller asks it: as `CardDef::flash_if` ("you may cast this spell as
/// though it had flash if you control a [subtype]", CR 307.5, 702.8) as the casting begins and not again (the rulings): Bard's
/// Company (Human), Illusion Spinners (Faerie), Colossal Rattlewurm (Desert); as `ModalDef::up_to_if` ("if you control a
/// Wizard as you cast this spell", CR 700.2) as modes are chosen: Flame of Anor; as a trigger's `only_if` ("whenever this
/// creature attacks or blocks while you control a Dinosaur", CR 603.2) as the event happens and not on resolution, since it is
/// no intervening "if" (CR 603.4): Burning Sun Cavalry.
pub fn you_control_a<const SUBTYPE: u16>(q: &dyn Query, asker: &Asker) -> bool {
    let Some(word) = Subtype::ALL.into_iter().find(|&s| s as u16 == SUBTYPE).map(|printed| q.words(asker.source).subtype(printed)) else {
        return false;
    };
    q.permanents_of(asker.controller).into_iter().any(|id| q.chars(id).has_subtype(word))
}

/// "When you control no artifacts, sacrifice this creature" and "When you control no other creatures, sacrifice this creature"
/// (CR 603.8, 109.5): the state trigger's condition. The controller controls no permanent of card type `TYPE` (`CardType as u8`);
/// with `OTHER`, the source itself is left out (judged by its id, not by counting). Covetous Dragon ("artifacts"),
/// Tethered Griffin ("enchantments") and Serendib Djinn ("lands") print it without "other"; Synod Centurion ("other artifacts") and
/// Emperor Crocodile ("other creatures") with it.
pub fn you_control_no_card_type<const TYPE: u8, const OTHER: bool>(q: &dyn Query, asker: &Asker) -> bool {
    let kind = CardType::ALL.into_iter().find(|&t| t as u8 == TYPE).expect("a card type's number");
    !q.permanents_of(asker.controller).into_iter().any(|id| (!OTHER || id != asker.source) && q.chars(id).is(kind))
}

/// "... can't be countered" (CR 101.2, layer 6) as the `StaticDef::apply` of a static ability that covers spells on the
/// stack (declared `everywhere`). Hexing Squelcher ("Spells you control") and Frenzied Baloth ("Creature spells you
/// control") print it.
pub fn cant_be_countered(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::CantBeCountered);
}

/// "This permanent doesn't untap during your untap step" (CR 502.3) as the `StaticDef::apply`, in `Layer::Ability`, of a
/// permanent's own static ability that applies to itself only some of the time (Bombur, Gentle Dreamer's "unless you have an
/// enduring story"): an ability of the permanent, so it goes with its abilities (CR 613.1f). Another permanent's "doesn't
/// untap" (Intruder Alarm, Infinite Coursework) is no ability of the permanents it is about and never a keyword of theirs:
/// it is `CardDef::untap_bans`.
pub fn does_not_untap(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::DoesNotUntap);
}

/// "[This creature]'s power and toughness are each equal to the number of cards in your hand" as the `StaticDef::apply` of the ability
/// (CR 604.3, 613.4a): characteristic-defining. "Your" hand is its controller's (CR 109.5). Psychosis Crawler and Aeon Chronicler
/// print it.
pub fn power_and_toughness_are_cards_in_your_hand(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let cards = q.state().hand_cards(q.controller(source)).count() as i32;
    chars.power = Some(cards);
    chars.toughness = Some(cards);
}

/// "This token's power and toughness are each equal to the number of [kind] counters on [the permanent that made it]" (CR 604.3, 613.4a),
/// `KIND` being the counter's place in `CounterKind::ALL`: on the permanent that made this token, or the token this is a copy of, and on
/// no other (CR 201.5a), counted as it stands. A merged permanent has this ability from whichever component is that token (CR 702.140e),
/// whose values say the name. Once that permanent has left the battlefield it has no counters (the rulings on both). The Ooze of Gutter
/// Grime (slime) and the Saproling of Saproling Burst (fade) print it.
pub fn power_and_toughness_are_the_counters_on_the_one_that_made_it<const KIND: usize>(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let state = q.state();
    let counters = state
        .obj(source)
        .copy
        .and_then(|values| values.source_named().or_else(|| state.merged_sources(&values).iter().find_map(|below| below.source_named())))
        .filter(|maker| state.battlefield().contains(maker))
        .map_or(0, |maker| state.obj(maker).counters(CounterKind::ALL[KIND]) as i32);
    chars.power = Some(counters);
    chars.toughness = Some(counters);
}

/// "... has flying" (CR 702.9, layer 6) as a static ability's `StaticDef::apply`. Dragon's Rage Channeler's delirium and Iron
/// Man Armor's equipped creature print it.
pub fn have_flying(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Flying);
}

/// "... loses flying" (CR 613.1f, layer 6) as a static ability's `StaticDef::apply`: the keyword is taken away from what the
/// ability applies to. Colossus Hammer and Starforged Sword print it for their equipped creature, and Earthbind grants it
/// for its enchanted creature.
pub fn lose_flying(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = Keywords(chars.keywords.0 & !(1 << Keyword::Flying as u8));
}

/// "... loses trample" (CR 613.1f, layer 6) as a static ability's `StaticDef::apply`. Archetype of Aggression prints it.
pub fn lose_trample(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = Keywords(chars.keywords.0 & !(1 << Keyword::Trample as u8));
}

/// "... loses hexproof" (CR 613.1f, layer 6) as a static ability's `StaticDef::apply`, every "hexproof from [quality]" with it
/// (CR 702.11e). Archetype of Endurance prints it.
pub fn lose_hexproof(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = Keywords(chars.keywords.0 & !(1 << Keyword::Hexproof as u8));
    chars.hexproof_from = HexproofFrom::NONE;
}

/// "... has reach" (CR 702.17, layer 6). Web, Hawkeye's Bow, The Black Arrow and Web-Shooters grant it.
pub fn have_reach(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Reach);
}

/// "... has reach and trample" (CR 702.17, 702.19, layer 6) as a static ability's `StaticDef::apply`. Nyxborn Hydra's enchanted
/// creature and Sphere Grid's creatures with +1/+1 counters have them.
pub fn have_reach_and_trample(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Reach).with(Keyword::Trample);
}

/// "... has reach and vigilance" (CR 702.17, 702.20, layer 6) as a static ability's `StaticDef::apply`: both in the one
/// function, so a card that gives the pair does not write it out. Lion Umbra prints it.
pub fn have_reach_and_vigilance(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Reach).with(Keyword::Vigilance);
}

/// "... has first strike" (CR 702.7, layer 6) as a static ability's `StaticDef::apply`. Razorkin Needlehead and Skilled
/// Battlecarver print it.
pub fn have_first_strike(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::FirstStrike);
}

/// "... has indestructible" (CR 702.12, layer 6) as a static ability's `StaticDef::apply`. Doctor Doom, Hammer of Nazahn's
/// equipped creature and Thrun, Breaker of Silence print it.
pub fn have_indestructible(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Indestructible);
}

/// "... has flying and vigilance" (CR 702.9, 702.20, layer 6). Class-F Shuttlecraft, Synthesizer Labship, Warden of the Inner
/// Sky and Essence Channeler print it.
pub fn have_flying_and_vigilance(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Flying).with(Keyword::Vigilance);
}

/// "... has flying and first strike" (CR 702.9, 702.7, layer 6) as a static ability's `StaticDef::apply`: both in the one
/// layer-6 effect. Wings of Aesthir, Wedgelight Rammer's 9+ striation and Angelic Destiny print it.
pub fn have_flying_and_first_strike(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Flying).with(Keyword::FirstStrike);
}

/// "... has flying and haste" (CR 702.9, 702.10, layer 6). Detective's Phoenix and Whiplash Wordsmith print it.
pub fn have_flying_and_haste(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Flying).with(Keyword::Haste);
}

/// "... has double strike and haste" (CR 702.4, 702.10, layer 6) as a static ability's `StaticDef::apply`: both in the one
/// layer-6 effect. Thrumming Hivepool and Blacksmith's Talent's level 3 print it.
pub fn have_double_strike_and_haste(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::DoubleStrike).with(Keyword::Haste);
}

/// "... has trample and haste" (CR 702.19, 702.10, layer 6) as a static ability's `StaticDef::apply`: both in the one layer-6
/// effect. Cori-Steel Cutter, Frostcliff Siege, Hero's Heirloom, Hofri Ghostforge and Ulvenwald Oddity print it.
pub fn have_trample_and_haste(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Trample).with(Keyword::Haste);
}

/// "... has vigilance, trample, and haste" (CR 702.20, 702.19, 702.10, layer 6) as a static ability's `StaticDef::apply`: all
/// three in the one layer-6 effect. Haunted Cloak and Mabel, Heir to Cragflame print it.
pub fn have_vigilance_trample_and_haste(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Vigilance).with(Keyword::Trample).with(Keyword::Haste);
}

/// "... has vigilance and haste" (CR 702.20, 702.10, layer 6) as a static ability's `StaticDef::apply`: both in the one layer-6 effect.
/// Harmonious Emergence prints it.
pub fn have_vigilance_and_haste(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Vigilance).with(Keyword::Haste);
}

/// "... has flying, menace and haste" (CR 702.9, 702.111, 702.10, layer 6). K'Vort-Class Raider's 4+ striation prints
/// it.
pub fn have_flying_menace_and_haste(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars
        .keywords
        .with(Keyword::Flying)
        .with(Keyword::Menace)
        .with(Keyword::Haste);
}

/// "... has hexproof" (CR 702.11, layer 6) as a static ability's `StaticDef::apply`. Kaito, Bane of Nightmares' ninja form,
/// Shardmage's Rescue's enchanted creature, Stoic Sphinx and Thrasta, Tempest's Roar print it.
pub fn have_hexproof(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Hexproof);
}

/// "... has hexproof and indestructible" (CR 702.11, 702.12, layer 6) as a static ability's `StaticDef::apply`: both in the one
/// effect. Tom Bombadil and Fleecemane Lion print it.
pub fn have_hexproof_and_indestructible(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Hexproof).with(Keyword::Indestructible);
}

/// "... has shroud" (CR 702.18a, layer 6) as a static ability's `StaticDef::apply`. Spectral Cloak's and Whispersilk Cloak's
/// creature and Sterling Grove's other enchantments print it.
pub fn have_shroud(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Shroud);
}

/// "[This] gets +1/+1 for each poison counter your opponents have." (CR 122.1f, 613.4c) as a static ability's `StaticDef::apply` with
/// `itself`: all opponents' counters together, read whenever characteristics are computed, so counters given by combat damage
/// count at once. Vishgraz, the Doomhive and Mycosynth Fiend print it.
pub fn plus_one_per_opposing_poison(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let state = q.state();
    let you = state.obj(source).controller;
    let poison: i32 = state.opponents(you).map(|opponent| state.player(opponent).poison() as i32).sum();
    chars.power = chars.power.map(|v| v + poison);
    chars.toughness = chars.toughness.map(|v| v + poison);
}

/// "... has intimidate" (CR 702.13, layer 6) as a static ability's `StaticDef::apply`. Cavern Lampad's enchanted creature,
/// Nuka-Nuke Launcher's and Executioner's Hood's equipped creatures print it.
pub fn have_intimidate(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Intimidate);
}

/// "... have horsemanship" (CR 702.31, layer 6) as a static ability's `StaticDef::apply`. Herald of Hoofbeats and The Girl in the
/// Fireplace print it.
pub fn have_horsemanship(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Horsemanship);
}

/// "[These] have split second" (CR 702.61a, layer 6): `StaticDef::apply` for a static ability that grants it, with
/// `your_spells_of_types` as its `affects`. Samut, Tyrant of Naktamun prints it.
pub fn have_split_second(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::SplitSecond);
}

/// "... can't be blocked" (CR 509.1b, layer 6) as a static ability's `StaticDef::apply`. Waterlogged Hulk's descend and June, Bounty
/// Hunter's two draws print it.
pub fn have_cant_be_blocked(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::CantBeBlocked);
}

/// "... has nonbasic landwalk" (CR 702.14, layer 6) as a static ability's `StaticDef::apply`: it can't be blocked as long as the
/// defending player controls a nonbasic land (CR 702.14c). Trailblazer's Boots prints it.
pub fn have_nonbasic_landwalk(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::NonbasicLandwalk);
}

/// "... has artifact landwalk" (CR 702.14, layer 6) as a static ability's `StaticDef::apply`: it can't be blocked as long as the
/// defending player controls an artifact land (CR 702.14c). Vectis Gloves prints it.
pub fn have_artifact_landwalk(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::ArtifactLandwalk);
}

/// "... has menace" (CR 702.111, layer 6) as a static ability's `StaticDef::apply`. Carnage Interpreter, Elenda, Saint of Dusk
/// and Great Ugly-Looking Goblin's creatures with +1/+1 counters print it.
pub fn have_menace(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Menace);
}

/// "... has deathtouch" (CR 702.2, layer 6) as a static ability's `StaticDef::apply`. Bow of Nylea's attacking creatures and
/// The Swarmweaver's delirium Insects and Spiders print it.
pub fn have_deathtouch(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Deathtouch);
}

/// "... have shadow" (CR 702.28, 613.1f) as a static ability's `StaticDef::apply`: the creature can block and be blocked only by
/// creatures with shadow. Shadow Sliver gives it to Slivers.
pub fn have_shadow(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Shadow);
}

/// "... have wither" (CR 702.80a, 613.1f) as a static ability's `StaticDef::apply`: damage the creature deals to a creature
/// is dealt as -1/-1 counters (CR 120.3d). Massacre Girl, Known Killer prints it.
pub fn have_wither(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Wither);
}

/// "... has infect" (CR 702.90a, layer 6) as a static ability's `StaticDef::apply`: its damage is dealt as poison counters to a
/// player (CR 120.3b, 702.90b) and as -1/-1 counters to a creature (CR 120.3d, 702.90c). Glistening Oil, Phyresis, Corrupted
/// Conscience and Grafted Exoskeleton (beside its +2/+2) give it to the enchanted or equipped creature; Viridian Betrayers has it
/// while an opponent is poisoned.
pub fn have_infect(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Infect);
}

/// "... has lifelink" (CR 702.15, layer 6) as a static ability's `StaticDef::apply`. Dáin's Company's Dwarf, Sheltered by Ghosts's
/// enchanted creature, Lo and Li's Noble creatures and Lesson spells, and Regal Caracal's Cats and Lyra Dawnbringer's Angels (beside their +1/+1) have it.
pub fn have_lifelink(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Lifelink);
}

/// "... has lifelink and menace" (CR 702.15, 702.111, layer 6) as a static ability's `StaticDef::apply`. Foggy Swamp Hunters and
/// Vadmir, New Blood print it.
pub fn have_lifelink_and_menace(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Lifelink).with(Keyword::Menace);
}

/// "... has vigilance and lifelink" (CR 702.20, 702.15, layer 6) as a static ability's `StaticDef::apply`. Batterbone's and
/// Batterskull's equipped creature and Teysa Karlov's creature tokens have it.
pub fn have_vigilance_and_lifelink(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Vigilance).with(Keyword::Lifelink);
}

/// "... has vigilance and trample" (CR 702.20, 702.19, layer 6) as a static ability's `StaticDef::apply`. Forebear's Blade's equipped
/// creature and Red XIII, Proud Warrior's other modified creatures have it.
pub fn have_vigilance_and_trample(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Vigilance).with(Keyword::Trample);
}

/// "... has trample and lifelink" (CR 702.19, 702.15, layer 6) as a static ability's `StaticDef::apply`. Loxodon Warhammer's and
/// Shadowspear's equipped creature and Unflinching Courage's enchanted creature have it.
pub fn have_trample_and_lifelink(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Trample).with(Keyword::Lifelink);
}

/// "... has deathtouch and lifelink" (CR 702.2, 702.15, layer 6) as a static ability's `StaticDef::apply`. Basilisk Collar's and
/// Dissection Tools' equipped creature.
pub fn have_deathtouch_and_lifelink(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Deathtouch).with(Keyword::Lifelink);
}

/// Delirium (an ability word, CR 207.2c) for a static ability's condition: four or more card types among the cards in the
/// graveyard of `source`'s controller, judged on the cards' characteristics as the layers made them. `mechanics::delirium` is
/// the same question outside the layers. `itself_with_delirium` (Dragon's Rage Channeler, Wildfire Wickerfolk), The
/// Swarmweaver's Insects and Spiders and Bloodbraid Marauder's cascade use it.
pub fn delirium(view: &dyn LayerQuery, source: ObjectId) -> bool {
    let state = view.state();
    let you = state.obj(source).controller;
    let mut seen = TypeSet::NONE;
    for card in state.graveyard_cards(you) {
        for t in view.chars(card).types.iter() {
            seen = seen.with(t);
        }
    }
    seen.iter().count() >= 4
}

/// The number of instant and sorcery cards in the graveyard of `source`'s controller (never tokens, CR 111.7), each judged as the
/// layers make it and counted once whether it is one or both, for the statics that count them. Spell mastery (`spell_mastery`) and
/// `power_is_instant_and_sorcery_cards_in_your_graveyard` use it.
pub fn instant_and_sorcery_cards_in_your_graveyard(view: &dyn LayerQuery, source: ObjectId) -> usize {
    let state = view.state();
    let you = state.obj(source).controller;
    state.graveyard_cards(you).filter(|&c| view.chars(c).is(CardType::Instant) || view.chars(c).is(CardType::Sorcery)).count()
}

/// "This creature's power is equal to the number of instant and sorcery cards in your graveyard" (CR 604.3, layer 7a): a
/// characteristic-defining ability, counted whenever characteristics are computed. Enigma Drake, Spellheart Chimera and Smoldering
/// Stagecoach print it.
pub fn power_is_instant_and_sorcery_cards_in_your_graveyard(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    chars.power = Some(instant_and_sorcery_cards_in_your_graveyard(q, source) as i32);
}

/// Spell mastery (an ability word, CR 207.2c) for a static ability's condition: two or more instant and/or sorcery cards in the
/// graveyard of `source`'s controller, judged on the cards' characteristics as the layers made them. `mechanics::spell_mastery`
/// is the same question outside the layers. Ghitu Lavarunner uses it; Fiery Impulse asks the other.
pub fn spell_mastery(view: &dyn LayerQuery, source: ObjectId) -> bool {
    instant_and_sorcery_cards_in_your_graveyard(view, source) >= 2
}

/// "... has defender" (CR 702.3, layer 6) as a static ability's `StaticDef::apply`. Spider-Man No More prints it.
pub fn have_defender(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Defender);
}

/// "... has vigilance" (CR 702.20, layer 6) as a static ability's `StaticDef::apply`. Ori, Keeper of Songs, Gideon's Memorial's
/// creature tokens and Teysa Karlov's print it.
pub fn have_vigilance(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Vigilance);
}

/// "... has toxic N" (CR 702.164a, 702.164b, layer 6) as a static ability's `StaticDef::apply`: one more instance of toxic, its
/// `N` added to the permanent's total toxic value. Necrogen Communion (toxic 2) and Prosthetic
/// Injector (toxic 1) print it.
pub fn have_toxic<const N: u16>(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.toxic += N;
}

/// "Each artifact you control" counted for a static ability (CR 613.4c): the permanents under the controller of `source` that
/// the earlier layers made artifacts, `source` itself among them if it is one. "+1/+1 for each artifact you control"
/// (below, Adaptive Omnitool and others) and Improvised Arsenal's "+1/+0 for each artifact you control" both count them.
pub fn artifacts_you_control(view: &dyn LayerQuery, source: ObjectId) -> i32 {
    let state = view.state();
    let you = state.obj(source).controller;
    state.battlefield().iter().filter(|&&id| state.obj(id).controller == you && view.chars(id).is(CardType::Artifact)).count() as i32
}

/// "Gets +1/+1 for each artifact you control" (CR 613.4c, layer 7c): "you" is the controller of the source, the object that has
/// the ability (CR 109.5, 113.6), counted as the earlier layers left every permanent, the source itself among them if it is an
/// artifact. The Construct token (Urza's Saga, Karn, Scion of Urza), Adaptive Omnitool's equipped creature and Iron Man
/// Armor's animated Equipment print it.
pub fn plus_one_plus_one_per_artifact_you_control(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    plus_per_artifact_you_control::<1, 1>(view, source, chars);
}

/// "Gets +`P`/+`T` for each artifact you control" (CR 613.4c, layer 7c), counted as `artifacts_you_control` does: the artifacts
/// under the source's controller as the earlier layers left them, the source among them if it is one. Machinist's Arsenal's
/// "+2/+2 for each artifact you control" is the same count at a different step.
pub fn plus_per_artifact_you_control<const P: i32, const T: i32>(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let n = artifacts_you_control(view, source);
    chars.power = chars.power.map(|v| v + n * P);
    chars.toughness = chars.toughness.map(|v| v + n * T);
}

/// "This creature gets +P/+T for each Aura attached to it" (CR 613.4c, layer 7c): the Auras attached to the source as the earlier
/// layers left them, whoever controls them. Rabid Wombat and Evershrike (+2/+2) and Gatherer of Graces (+1/+1) print it.
pub fn plus_per_aura_attached<const P: i32, const T: i32>(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let aura = q.words(source).subtype(Subtype::Aura);
    let n = q.state().battlefield().iter().filter(|&&id| q.state().obj(id).attached_to == Some(source) && q.chars(id).has_subtype(aura)).count() as i32;
    chars.power = chars.power.map(|v| v + n * P);
    chars.toughness = chars.toughness.map(|v| v + n * T);
}

/// "Gets +1/+1 for each artifact and/or enchantment you control" (CR 613.4c, layer 7c): "you" is the controller of the source
/// (CR 109.5), whoever controls the creature that gets it; a permanent that is both counts once, and the source counts itself if it
/// is either. All That Glitters, Nettlecyst and Portrait of Michiko print it.
pub fn plus_one_plus_one_per_artifact_and_or_enchantment_you_control(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let n = crate::lands::count_you_control(view, source, &|c| c.is(CardType::Artifact) || c.is(CardType::Enchantment));
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

/// "Gets +1/+1 for each land you control" (CR 613.4c, layer 7c): "you" is the controller of the source (CR 109.5), whoever controls
/// the creature that gets it, and the lands are counted as the earlier layers made them. Blackblade Reforged, Crystalline Armor and Branch of
/// Boseiju print it.
pub fn plus_one_plus_one_per_land_you_control(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let n = crate::lands::count_you_control(view, source, &|c| c.is(CardType::Land));
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

/// "Gets +1/+1 for each card in your hand" (CR 613.4c, layer 7c): "you" is the controller of the source (CR 109.5), whoever controls
/// the creature that gets it, and the hand is counted whenever characteristics are computed. Empyrial Plate and Vision of the
/// Unspeakable print it.
pub fn plus_one_plus_one_per_card_in_your_hand(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let n = view.state().hand_cards(view.controller(source)).count() as i32;
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

/// "Enchanted creature gets +1/+1 for each enchantment you control" (CR 613.4c, layer 7c): "you" is the controller of the source,
/// the Aura (CR 109.5), counted as the earlier layers left every permanent, the Aura itself among them. Ethereal Armor and Tempest
/// Technique print it.
pub fn plus_one_plus_one_per_enchantment_you_control(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let state = view.state();
    let you = state.obj(source).controller;
    let n = state.battlefield().iter().filter(|&&id| state.obj(id).controller == you && view.chars(id).is(CardType::Enchantment)).count() as i32;
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

/// "[This creature / Enchanted creature / Equipped creature] gets +1/+1 for each creature you control" (CR 613.4c, layer 7c): "you" is
/// the controller of the source (CR 109.5), whoever controls the creature that gets it; the creatures are counted as the earlier
/// layers made them, the one that gets it among them if it is yours. Crown of Gondor, Horn of Valhalla, Kemba's Banner, Pennon
/// Blade, Shanna, Sisay's Legacy and Sigil of the Nayan Gods print it.
pub fn plus_one_plus_one_per_creature_you_control(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let n = crate::lands::count_you_control(view, source, &|c| c.is(CardType::Creature));
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

/// "... is a [color] ..." (CR 105.3, 613.1e, layer 5) as a static ability's `StaticDef::apply`, `COLOR` a `Color` as `u8`:
/// that color and no other. The color is a word of the source's own rules text (CR 612.2), so a text-changing effect changes
/// it. Frogify, Amphibian Downpour, Kenrith's Transformation and Life and Limb print it.
pub fn color_alone<const COLOR: u8>(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    chars.colors = ColorSet::of(view.words(source).color(Color::ALL[COLOR as usize]));
}

/// "[This creature]'s power is equal to the number of creatures you control" (CR 604.3, layer 7a): a characteristic-defining
/// ability, the creature itself among those counted if it is one. Adeline, Resplendent Cathar and Esgaroth Garrison print it.
pub fn power_is_creatures_you_control(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    chars.power = Some(crate::lands::count_you_control(q, source, &|c| c.is(CardType::Creature)));
}

/// "This creature's power is equal to the greatest mana value among [artifacts or creatures] you control" (CR 604.3, 202.3, layer 7a):
/// a characteristic-defining ability over the permanents of card type `TYPE` (`CardType as u8`), 0 with none. It works in every zone:
/// off the battlefield "you" is the card's owner (CR 109.5). The source is counted while it is such a permanent itself; {X} in a cost
/// counts as 0 on the battlefield (CR 107.3), and each permanent's controller is read through the view (CR 613.1b). Daretti,
/// Rocketeer Engineer (artifacts) and Dodgy Jalopy (creatures) print it.
pub fn power_is_greatest_mana_value_among_type_you_control<const TYPE: u8>(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let controller = q.controller(source);
    let greatest = q
        .state()
        .battlefield()
        .iter()
        .filter(|&&id| q.controller(id) == controller)
        .filter_map(|&id| {
            let c = q.chars(id);
            (c.types.0 & (1 << TYPE) != 0).then(|| q.mana_value(id, &c))
        })
        .max()
        .unwrap_or(0);
    chars.power = Some(greatest as i32);
}

/// "[This creature]'s power is equal to the number of artifacts you control" (CR 604.3, layer 7a): a characteristic-defining
/// ability, counted as the earlier layers left every permanent, the creature itself among them if it is an artifact.
/// Mendicant Core, Guidelight, Filigree Attendant, Cephalopod Sentry and Bronze Guardian print it.
pub fn power_is_artifacts_you_control(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    chars.power = Some(crate::lands::count_you_control(q, source, &|c| c.is(CardType::Artifact)));
}

/// "Gets +1/+0 for each other artifact you control" (CR 613.4c, layer 7c): the artifacts as the earlier layers made them, under
/// the control of the source's controller, the source itself not among them. Krang, Master Mind and Iron Man, Master of
/// Machines print it.
pub fn plus_power_per_other_artifact_you_control(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let artifacts = crate::lands::count_you_control(view, source, &|c| c.is(CardType::Artifact));
    let itself = i32::from(view.chars(source).is(CardType::Artifact));
    chars.power = chars.power.map(|v| v + artifacts - itself);
}

/// "Gets +`P`/+`T` for each other [subtype] you control" (CR 613.4c, layer 7c): the other permanents under the source's
/// controller's control that have the creature type `SUBTYPE` (a `Subtype` as `u16`, `lands::sub`) as the earlier layers made them,
/// the type read through the words of the source's text (CR 612.2), counted again whenever characteristics are computed. Boneclub
/// Berserker (Goblin, +2/+0) and Persistent Marshstalker (Rat, +1/+0) print it.
pub fn plus_per_other_subtype_you_control<const SUBTYPE: u16, const P: i32, const T: i32>(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let Some(word) = subtype_word(view, source, SUBTYPE) else { return };
    let others = crate::lands::count_you_control(view, source, &|c| c.has_subtype(word)) - i32::from(view.chars(source).has_subtype(word));
    chars.power = chars.power.map(|v| v + others * P);
    chars.toughness = chars.toughness.map(|v| v + others * T);
}

/// "... gets +1/+1 for each +1/+1 counter on this [permanent]" (CR 122.1, 613.4c) as a static ability's `StaticDef::apply`: the
/// counters are the source's own, not those on what the ability affects. Lion Sash's equipped creature, and Glyph Elemental's and
/// Nyxborn Hydra's enchanted creature, get it.
pub fn plus_one_for_each_plus_one_counter_on_this(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let n = q.state().obj(source).counters(CounterKind::PlusOne).max(0);
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

/// "... has trample" (CR 702.19, layer 6) as a static ability's `StaticDef::apply`. Ajani's Anguish, Keen-Eyed Curator, Orcrist
/// and Rancor print it.
pub fn have_trample(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Trample);
}

/// "... has fear" (CR 702.36, layer 6) as a static ability's `StaticDef::apply`. Fear and Mask of Riddles print it.
pub fn have_fear(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Fear);
}

/// "... has double strike and trample" (CR 702.4, 702.19, layer 6) as a static ability's `StaticDef::apply`. Embercleave and
/// Leyline Axe print it.
pub fn have_double_strike_and_trample(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::DoubleStrike).with(Keyword::Trample);
}

/// "... has double strike" (CR 702.4, layer 6) as a static ability's `StaticDef::apply`. Hard-Won Jitte's equipped creature,
/// Fireshrieker's, Burnout Bashtronaut's (at max speed) and Boldwyr Aggressor's other Giants print it.
pub fn have_double_strike(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::DoubleStrike);
}

/// "If this card is in your opening hand, you may begin the game with it on the battlefield" (CR 103.6a), for `CardDef::opening_hand`:
/// any player may, nothing else is required. The Leylines (Punishment and Resonance) and Leyline Axe print it.
pub const BEGIN_ON_THE_BATTLEFIELD: OpeningHandAction = OpeningHandAction { condition: in_any_opening_hand, counter: None, exile_from_hand: 0 };

fn in_any_opening_hand(_: &dyn Query, _: &Asker) -> bool {
    true
}

/// "This creature gets +1/+0 as long as any player controls a [color] permanent" (layer 7c) as a static ability's
/// `StaticDef::apply`, `COLOR` a `Color` as `u8`: no matter how many there are, and whoever controls them. The color is a
/// word of the source's text (CR 612.2), and a permanent's color is what the layers before this one made it. Knight of
/// Grace (black) and Knight of Malice (white) print it.
pub fn plus_one_zero_while_any_player_controls<const COLOR: u8>(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let color = view.words(source).color(Color::ALL[COLOR as usize]);
    let state = view.state();
    if state.battlefield().iter().any(|&id| view.chars(id).colors.has(color)) {
        chars.power = chars.power.map(|p| p + 1);
    }
}

/// The permanent an event put onto the battlefield (CR 603.6a): a zone change to the battlefield, a token's creation
/// included. What stops "[permanents] entering" from causing abilities to trigger asks it of the event, then judges the
/// permanent as it exists on the battlefield (`Query::chars` of the new object: copy effects and the other continuous effects
/// that apply to it, the rulings' March of the Machines). Torpor Orb, Doorkeeper Thrull and Hushbringer read it.
pub fn entering(event: &Event) -> Option<ObjectId> {
    match *event {
        Event::ZoneChange { new, to, .. } if to.is(ZoneKind::Battlefield) => Some(new),
        _ => None,
    }
}

/// Whether an event is a creature dying that causes this ability to trigger (CR 700.4, 603.10a): a creature put into a
/// graveyard from the battlefield, judged as it last existed there (a land that had become a creature dies as a creature).
/// Two abilities the event matches are not caused by the dying (the rulings of Hushbringer, Teysa Karlov and Drivnod): one
/// whose trigger event is the sacrifice that caused it (CR 701.21a, "whenever you sacrifice a creature"; the engine tells it
/// from its condition, `Triggering::on_sacrifice`), and the dying card's own ability that triggers when it is put into a
/// graveyard from anywhere, which functions from the graveyard it reached.
/// Hushbringer ("creatures ... dying don't cause abilities to trigger"), Teysa Karlov and Drivnod, Carnage Dominus ("if a
/// creature dying causes a triggered ability ... to trigger") ask it.
pub fn creature_dying(q: &dyn Query, event: &Event, triggering: &Triggering) -> bool {
    match *event {
        Event::ZoneChange { old, new, from, to, .. } if from.is(ZoneKind::Battlefield) && to.is(ZoneKind::Graveyard) => {
            q.chars(old).is(CardType::Creature) && triggering.source != new && !triggering.on_sacrifice(event)
        }
        _ => false,
    }
}

/// "If a permanent entering causes a triggered ability of a permanent you control to trigger, that ability triggers an
/// additional time" (CR 603.2d, 603.6a) as a `CardDef::additional_triggers` entry: the permanent's own enters abilities and
/// every other ability its entering triggers, whoever controls the permanent (the rulings). Elesh Norn, Mother of Machines,
/// Yarok, the Desecrated, Starfield Vocalist and Virtue of Knowledge print it.
pub fn permanent_entering_triggers_again(_: &dyn Query, asker: &Asker, event: &Event, triggering: &Triggering) -> bool {
    entering(event).is_some() && triggering.of_a_permanent_controlled_by(asker.controller)
}

/// "If a creature dying causes a triggered ability of a permanent you control to trigger, that ability triggers an additional
/// time" (CR 603.2d) as a `CardDef::additional_triggers` entry; what counts as the dying is [`creature_dying`]. Teysa Karlov
/// and Drivnod, Carnage Dominus print it.
pub fn creature_dying_triggers_again(q: &dyn Query, asker: &Asker, event: &Event, triggering: &Triggering) -> bool {
    triggering.of_a_permanent_controlled_by(asker.controller) && creature_dying(q, event, triggering)
}

/// "If a creature attacking causes a triggered ability of a permanent you control to trigger, that ability triggers an
/// additional time" (CR 603.2d, 508.2a) as a `CardDef::additional_triggers` entry: abilities whose trigger is a creature being
/// declared as an attacker, "whenever [this] attacks" and "whenever you attack" alike, not one that triggers on something else
/// attacking does, such as becoming tapped (the rulings). Isshin, Two Heavens as One and Windcrag Siege (Mardu) print it.
pub fn creature_attacking_triggers_again(_: &dyn Query, asker: &Asker, event: &Event, triggering: &Triggering) -> bool {
    matches!(event, Event::Attacks { .. } | Event::AttackersDeclared { .. }) && triggering.of_a_permanent_controlled_by(asker.controller)
}

/// "Room abilities of dungeons you own trigger an additional time" (CR 603.2d, 309.4c): the ability's source is a dungeon card its
/// controller owns. The same room's ability triggers again; the venture marker moves once (the 2021-07-23 ruling on Hama Pashar, Ruin
/// Seeker, which prints it; Dungeon Delver gives it to commander creatures).
pub fn room_of_a_dungeon_you_own_triggers_again(q: &dyn Query, asker: &Asker, _: &Event, triggering: &Triggering) -> bool {
    q.obj(triggering.source).owner == asker.controller && q.chars(triggering.source).is(CardType::Dungeon)
}

/// "Creatures entering don't cause abilities to trigger" (CR 603.2, 603.6a) as a `CardDef::trigger_rules` entry: an
/// event that puts a creature onto the battlefield triggers no ability, the creature's own enters abilities included and
/// whoever controls them. Replacement effects and "as [this] enters" are not triggered abilities (CR 614.1c) and still
/// apply. Torpor Orb, Tocatli Honor Guard and Hushwing Gryff print it; Hushbringer prints it with "or dying".
pub fn creatures_entering_dont_trigger(q: &dyn Query, _: &Asker, event: &Event, _: &Triggering) -> bool {
    entering(event).is_some_and(|permanent| q.chars(permanent).is(CardType::Creature))
}

/// "Players can't cast spells from graveyards or libraries" (CR 101.2, 601.3) as a `CardDef::cast_rules` entry: anyone's, from any
/// of them. A card exiled from a library and cast is cast from exile, and playing a land is not casting (CR 305.1).
/// Grafdigger's Cage and Weathered Runestone print it.
pub fn players_cant_cast_from_graveyards_or_libraries(_: &dyn Query, _: &Asker, _: PlayerId, from: Zone) -> bool {
    !matches!(from.kind(), ZoneKind::Graveyard | ZoneKind::Library)
}

/// "Your opponents can't cast spells during your turn" (CR 101.2) as a `CardDef::cast_rules` entry: the opponents of the
/// permanent's controller may not cast while it is that controller's turn. Voice of Victory, Jennifer Walters, Dragonlord
/// Dromoka and Kutzil, Malamet Exemplar print it.
pub fn opponents_cant_cast_spells_during_your_turn(q: &dyn Query, asker: &Asker, caster: PlayerId, _from: Zone) -> bool {
    !(q.state().turn.active == asker.controller && caster != asker.controller)
}

/// "Each opponent can cast spells only any time they could cast a sorcery" (CR 101.2, 307.1) as a `CardDef::cast_rules` entry: an
/// opponent of the permanent's controller may cast only as the active player, in a main phase, with the stack empty, so never
/// while a spell or ability is resolving. It forbids, so no permission to cast at another time gets past it. Teferi, Time
/// Raveler and Teferi, Mage of Zhalfir print it.
pub fn opponents_cast_spells_only_as_sorceries(q: &dyn Query, asker: &Asker, caster: PlayerId, _from: Zone) -> bool {
    let s = q.state();
    caster == asker.controller || (caster == s.turn.active && s.turn.step().is_main() && s.stack.is_empty())
}

/// "During your turn, your opponents can't ... activate abilities of artifacts, creatures, or enchantments" (CR 101.2, 602.5)
/// as a `CardDef::activation_rules` entry. Judged on the source as it is now, on the battlefield: a card in a hand or graveyard
/// is no artifact, creature or enchantment permanent, so its cycling, channel or unearth still works. Mana abilities are barred
/// too (the text has no exception), loyalty abilities of a permanent that is no such type and special actions (CR 116.2) stay
/// allowed. "Your opponents" is the activator, not the source's controller: an ability any player may activate (Armageddon
/// Clock's, CR 602.2) is barred to an opponent on a Clock this player controls, and this player may still activate the one on a
/// Clock an opponent controls. Grand Abolisher and Myrel, Shield of Argive print it.
pub fn opponents_cant_activate_permanent_abilities_during_your_turn(q: &dyn Query, asker: &Asker, activator: PlayerId, source: ObjectId, _: &ActivatedDef) -> bool {
    let chars = q.chars(source);
    !(q.state().turn.active == asker.controller
        && activator != asker.controller
        && q.is_on_battlefield(source)
        && (chars.is(CardType::Artifact) || chars.is(CardType::Creature) || chars.is(CardType::Enchantment)))
}

/// "Players can't play lands" (CR 101.2, 305.1) as a `CardDef::land_play_rules` entry: any player, any land, from anywhere and
/// whatever allows the play. A land put onto the battlefield is not played (the ruling). Worms of the Earth and Territorial Dispute
/// print it.
pub fn no_one_may_play_lands(_: &dyn Query, _: &Asker, _: PlayerId, _: ObjectId, _: CardId) -> bool {
    false
}

/// "If an opponent would begin an extra turn, that player skips that turn instead" (CR 614.10, 500.7) as a `CardDef::turn_begin`
/// entry: a turn an effect created, of an opponent of the source's controller as it would begin. The turn never begins, and nothing is
/// used up: the next extra turn that opponent would begin is skipped too. Trouble in Pairs and Stranglehold print it.
pub const OPPONENTS_SKIP_EXTRA_TURNS: TurnBeginRule = TurnBeginRule {
    applies: |q, asker, turn| turn.extra && q.state().opponents(asker.controller).any(|o| o == turn.player),
    on_skip: None,
    question: None,
    hint: "you skip this extra turn",
};

/// "If a player would begin an extra turn, that player skips that turn instead" (CR 614.10, 500.7) as a `CardDef::turn_begin` entry: a turn
/// an effect created, anyone's, as it would begin. The turn never begins, and nothing is used up. Ugin's Nexus and Gerrard's Hourglass
/// Pendant print it.
pub const PLAYERS_SKIP_EXTRA_TURNS: TurnBeginRule = TurnBeginRule { applies: |_, _, turn| turn.extra, ..OPPONENTS_SKIP_EXTRA_TURNS };

/// "Players can't gain life" (CR 119.7) as a `CardDef::cant_gain_life` entry: every player, its controller included, while
/// the permanent is on the battlefield. Sunspine Lynx, Giant Cindermaw, Rampaging Ferocidon, Leyline of Punishment, Everlasting
/// Torment and Havoc Festival print it.
pub fn players_cant_gain_life(_: &dyn Query, _: &Asker, _: PlayerId) -> bool {
    true
}

/// "Your opponents can't gain life" (CR 119.7, 102.2) as a `CardDef::cant_gain_life` entry: every player but its controller.
/// Knight of Dusk's Shadow, Erebos, God of the Dead, Gríma Wormtongue, Quakebringer and The Lord of Pain print it.
pub fn opponents_cant_gain_life(_: &dyn Query, asker: &Asker, player: PlayerId) -> bool {
    player != asker.controller
}

fn hand_of_its_controller(_: &dyn Query, asker: &Asker, player: PlayerId) -> bool {
    player == asker.controller
}

fn hand_of_an_opponent(_: &dyn Query, asker: &Asker, player: PlayerId) -> bool {
    player != asker.controller
}

/// "Your maximum hand size is reduced by `n`" (CR 402.2, 613.11) as a `CardDef::play_rules` entry. Thought Eater, Thought
/// Nibbler and Thought Devourer print it.
pub const fn your_maximum_hand_size_is_reduced_by(n: u32) -> PlayRule {
    PlayRule::MaximumHandSizeReducedOf(hand_of_its_controller, n)
}

/// "Each opponent's maximum hand size is reduced by `n`" (CR 402.2, 102.2, 613.11) as a `CardDef::play_rules` entry. Gnat Miser,
/// Locust Miser and Jin-Gitaxias, Core Augur print it.
pub const fn each_opponents_maximum_hand_size_is_reduced_by(n: u32) -> PlayRule {
    PlayRule::MaximumHandSizeReducedOf(hand_of_an_opponent, n)
}

/// "You can't lose the game" (CR 104.3) as a `CardDef::loss_rules` entry: however its controller would lose - 0 or less life, a
/// draw from an empty library, ten poison counters, an effect that says so - they don't, while the permanent is on the
/// battlefield with its abilities. A concession is no effect and still loses (CR 104.3a). Platinum Angel and Herald of
/// Eternal Dawn print it.
pub fn you_cant_lose_the_game(_: &dyn Query, asker: &Asker, player: PlayerId, _: LossReason) -> bool {
    player == asker.controller
}

/// "You don't lose the game for having 0 or less life" (CR 104.3b, 704.5a) as a `CardDef::loss_rules` entry: only that
/// loss reason is prevented; drawing from an empty library or having ten poison counters still causes a loss. Phyrexian Unlife
/// and Georgiou, Terran Emperor print it.
pub fn you_cant_lose_from_life(_: &dyn Query, asker: &Asker, player: PlayerId, reason: LossReason) -> bool {
    player == asker.controller && reason == LossReason::Life
}

/// "Your opponents can't win the game" (CR 104.2b, 102.2) as a `CardDef::win_rules` entry: an effect that says an opponent wins
/// does nothing. Platinum Angel and Herald of Eternal Dawn print it.
pub fn your_opponents_cant_win_the_game(_: &dyn Query, asker: &Asker, player: PlayerId) -> bool {
    player != asker.controller
}

/// "Skip your draw step" (CR 614.10, 504.1) as a `CardDef::skip_steps` entry: the controller's draw step is skipped in every turn
/// (the step does not begin, so nothing triggers at it). Recycle, Null Profusion, Necropotence, Necrodominance,
/// Yawgmoth's Bargain, Symbiotic Deployment, Colfenor's Plans and Wild Wasteland print it exactly.
pub fn skip_your_draw_step(_: &dyn Query, asker: &Asker, player: PlayerId) -> bool {
    player == asker.controller
}

/// "Players skip their [untap / upkeep] steps" (CR 614.10) as a `CardDef::skip_steps` entry: every player, in every turn; the step does not
/// begin, so nothing triggers at it. Stasis, Sands of Time (untap) and Eon Hub (upkeep) print it.
pub fn each_player_skips_the_step(_: &dyn Query, _: &Asker, _: PlayerId) -> bool {
    true
}

/// "Creatures you control can't have -1/-1 counters put on them" (CR 122.6, 101.2) as a `CardDef::counter_bans` entry: by damage
/// from a source with wither or infect (CR 120.3d, which is still damage dealt), by an effect, or as the creature enters with
/// them (persist's, CR 702.79a, 122.6), judged on the creature as it would have them and under the player it would be
/// controlled by. The counters already on a creature stay (the 2011-06-01 ruling). Darksteel Angel and Melira, Sylvok Outcast
/// print it.
pub fn no_minus_counters_on_your_creatures(q: &dyn Query, asker: &Asker, object: ObjectId, controller: PlayerId, kind: CounterKind) -> bool {
    kind == CounterKind::MinusOne && controller == asker.controller && q.chars(object).is(CardType::Creature)
}

/// "You have shroud" (CR 702.18a) as a `CardDef::player_keywords` entry: the permanent's controller, while it is on the
/// battlefield with its abilities. True Believer and Ivory Mask print it.
pub const YOU_HAVE_SHROUD: PlayerKeywordRule = PlayerKeywordRule { keyword: Keyword::Shroud, applies: you };

/// "You have hexproof" (CR 702.11c) as a `CardDef::player_keywords` entry: the permanent's controller, while it is on the
/// battlefield with its abilities, can't be the target of spells or abilities their opponents control. Crystal Barricade,
/// Leyline of Sanctity and Witchbane Orb print it.
pub const YOU_HAVE_HEXPROOF: PlayerKeywordRule = PlayerKeywordRule { keyword: Keyword::Hexproof, applies: you };

/// "You": the source's controller, as a [`PlayerKeywordRule`] or a [`PlayerProtectionRule`] reads it.
pub(crate) fn you(q: &dyn LayerQuery, source: ObjectId, player: PlayerId) -> bool {
    q.state().obj(source).controller == player
}

/// "Players can't draw cards" (CR 121.1, 101.2) as a `CardDef::cant_draw` entry: every player, its controller included, however
/// many cards. A spell or ability that would draw still resolves and does its other things (the ruling). Mornsong Aria and
/// Maralen of the Mornsong print it.
pub fn players_cant_draw(_: &dyn Query, _: &Asker, _: PlayerId, _: u32) -> bool {
    true
}

/// Whether `n` more cards would be more than one card `player` has drawn this turn (CR 121.2b): the limit of "can't draw
/// more than one card each turn", counted from the history, so the cards drawn before the permanent arrived count
/// (Narset, Parter of Veils' ruling) and a draw a replacement effect replaced does not (CR 614.6). Spirit of the Labyrinth,
/// Narset, Parter of Veils and Leovold, Emissary of Trest print the limit.
pub fn more_than_one_card_drawn_this_turn(q: &dyn Query, player: PlayerId, n: u32) -> bool {
    crate::history::drawn_this_turn(q, player) as u32 + n > 1
}

/// "Each opponent can't draw more than one card each turn" (CR 121.2b) as a `CardDef::cant_draw` entry: every player but
/// its controller. Narset, Parter of Veils and Leovold, Emissary of Trest print it.
pub fn opponents_cant_draw_more_than_one_card_each_turn(q: &dyn Query, asker: &Asker, player: PlayerId, n: u32) -> bool {
    player != asker.controller && more_than_one_card_drawn_this_turn(q, player, n)
}

/// "Each opponent can't venture into the dungeon more than once each turn" (CR 101.2, 701.49) as a `CardDef::cant_venture` entry:
/// every player but its controller who has ventured this turn, before the permanent arrived too, and into Undercity for the
/// initiative as well (CR 701.49d). Keen-Eared Sentry prints it.
pub fn opponents_cant_venture_more_than_once_each_turn(q: &dyn Query, asker: &Asker, player: PlayerId) -> bool {
    player != asker.controller && q.history().any(EventQuery::kind(EventMask::VENTURED).player(player).this_turn())
}

/// "Damage can't be prevented" (CR 615.12) as a `CardDef::unpreventable_damage` entry: all damage, from any source, combat
/// or not, while the permanent is on the battlefield. Sunspine Lynx, Leyline of Punishment and Everlasting Torment print it.
pub fn damage_cant_be_prevented(_: &dyn Query, _: &Asker, _: ObjectId, _: Target, _: bool) -> bool {
    true
}

/// "As long as this creature has N or more +1/+1 counters on it" (CR 122.1, 604.1): only +1/+1 counters are counted, asked again
/// whenever characteristics are computed, so it follows the counters as they come and go. Skyknight Squire (three) and Vadmir,
/// New Blood (four) print it.
pub fn itself_with_plus_one_counters<const N: u32>(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && q.state().obj(source).counters(CounterKind::PlusOne) >= N as _
}

/// "As long as it has a [kind] counter on it" (CR 122.1, 604.1), `KIND` a `CounterKind` as `usize`: asked again whenever
/// characteristics are computed. Myojin of Cleansing Fire, Myojin of Infinite Rage and Myojin of Night's Reach (divinity) and Thunderblust
/// (-1/-1) print it.
pub fn itself_with_a_counter_of_kind<const KIND: usize>(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && q.state().obj(source).counters(CounterKind::ALL[KIND]) > 0
}

/// "This creature ... as long as it's untapped" (CR 604.1): Giant Tortoise and Illusion Spinners.
pub fn itself_while_untapped(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && !q.state().obj(source).tapped
}

/// "As long as enchanted land is a basic Mountain, Goblin creatures get ..." (CR 604.1, 613.4c): every Goblin creature while the
/// land this Aura enchants is a basic Mountain, both read through the words of the Aura's text (CR 612.2) and the land as the
/// layers made it. Goblin Caves and Goblin Shrine print it.
pub fn goblin_creatures_while_enchanted_land_is_basic_mountain(q: &dyn LayerQuery, source: ObjectId, _: ObjectId, so_far: &Chars) -> bool {
    q.state().obj(source).attached_to.is_some_and(|land| q.chars(land).supertypes.basic && q.chars(land).has_subtype(q.words(source).subtype(Subtype::Mountain)))
        && so_far.has_subtype(q.words(source).subtype(Subtype::Goblin))
        && so_far.is(CardType::Creature)
}

/// "Gets +P/+T" (CR 613.4c): the power and toughness change of an Equipment's, Aura's or permanent's static ability, as the
/// `apply` of a `Layer::PtModify` static (a negative number is a minus). Cori-Steel Cutter, Embercleave, Grafted Wargear,
/// Doc Ock's Tentacles and the other plain "+N/+M" statics print it.
pub fn plus_pt<const P: i32, const T: i32>(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.power = chars.power.map(|v| v + P);
    chars.toughness = chars.toughness.map(|v| v + T);
}

/// "[Gets] +1/+1 for each charge counter on this" and "+X/+X, where X is the number of charge counters on this" (CR 613.4c, 122.1), as the
/// `apply` of a `Layer::PtModify` static: the source's counters are counted each time the layer is, so a counter put on it counts at once.
/// Door of Destinies, Excalibur II and Opaline Bracers print it.
pub fn plus_one_plus_one_per_charge_counter_on_this(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    plus_pt_per_counter_on_this::<{ CounterKind::Charge as usize }, 1, 1>(q, source, chars);
}

/// "[Gets] +P/+T for each [KIND] counter on this" (CR 613.4c, 122.1), as the `apply` of a `Layer::PtModify` static: the source's
/// counters are counted each time the layer is, whichever permanent gets the bonus. `KIND` is the counter's place in
/// `CounterKind::ALL`. Earthen Goo (+1/+1, itself) and Glacial Plating (+3/+3, enchanted creature) print it with age counters.
pub fn plus_pt_per_counter_on_this<const KIND: usize, const P: i32, const T: i32>(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let n = q.state().obj(source).counters(CounterKind::ALL[KIND]);
    chars.power = chars.power.map(|v| v + P * n);
    chars.toughness = chars.toughness.map(|v| v + T * n);
}

/// "[Gets] +1/+0 for each [KIND] counter on this" (CR 613.4c, 122.1), as the `apply` of a `Layer::PtModify` static: the source's
/// counters are counted each time the layer is, and the toughness is left alone. `KIND` is the counter's place in
/// `CounterKind::ALL`. Infinite Hourglass (time) and Crescendo of War (strife) print it.
pub fn plus_one_power_per_counter_on_this<const KIND: usize>(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    plus_pt_per_counter_on_this::<KIND, 1, 0>(q, source, chars);
}

/// "Creatures you control get +1/+1." (CR 613.4c, layer 7c): every creature its controller controls, itself among them once
/// it is one (an Opalescence-animated Glorious Anthem pumps itself), judged on what the earlier layers made each object.
/// Glorious Anthem, Warleader's Call and Cosmium Kiln (Clay-Fired Bricks' back face) print it.
pub const CREATURES_YOU_CONTROL_GET_PLUS_ONE: StaticDef =
    static_ability(Layer::PtModify, your_creatures, plus_pt::<1, 1>, "Creatures you control get +1/+1.");

/// "... is a creature in addition to its other types" (CR 205.1b, 613.1d, layer 4) as a static ability's `apply`: the type is
/// added and every other type is kept. Ensoul Artifact, March of the Machines, Opalescence and a station card's striation
/// print it.
pub fn creature_too(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.types = chars.types.with(CardType::Creature);
}

/// "... is an artifact in addition to its other types" (CR 205.1b, 613.1d, layer 4): `creature_too` for artifact. Mycosynth
/// Lattice prints it.
pub fn artifact_too(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.types = chars.types.with(CardType::Artifact);
}

/// "... is an artifact creature" (CR 205.1b, 613.1d, layer 4): both types are added, whatever an effect applied before it left of
/// them, and every other type is kept. Living metal, Midnight Mangler, Phoenix Fleet Airship, War Balloon and Grond, the
/// Gatebreaker print it.
pub fn artifact_creature_too(view: &dyn LayerQuery, object: ObjectId, chars: &mut Chars) {
    artifact_too(view, object, chars);
    creature_too(view, object, chars);
}

/// "... is an enchantment in addition to its other types" (CR 205.1b, 613.1d, layer 4): `creature_too` for enchantment. Enchanted
/// Evening prints it.
pub fn enchantment_too(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.types = chars.types.with(CardType::Enchantment);
}

/// "... is a land in addition to its other types" (CR 205.1b, 613.1d, layer 4): `creature_too` for land, which gives it no land
/// type and so no mana ability (CR 305.6). Toph, the First Metalbender and Awakened Skyclave print it.
pub fn land_too(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.types = chars.types.with(CardType::Land);
}

/// Set power and toughness each to the affected permanent's mana value (CR 613.4b, 202.3).
/// Animate Artifact, March of the Machines and Opalescence use this operation.
pub fn base_mana_value(q: &dyn LayerQuery, _: ObjectId, affected: ObjectId, chars: &mut Chars) {
    let value = q.mana_value(affected, &q.chars(affected)) as i32;
    chars.power = Some(value);
    chars.toughness = Some(value);
}

/// "Has base power and toughness P/T" (CR 613.4b, layer 7b) as a static ability's `apply`: it sets the power and toughness
/// the counters and effects that modify them (layer 7c) then apply to. Humility and Eaten by Piranhas (1/1), Hexdrinker (4/4
/// and 6/6), Kaito's Ninja (3/4), Puppet Crafting (5/5), Wrecking Ball Arm (7/7) and a station card's striation (Wurmwall
/// Sweeper's 2/2, CR 722.2b) print it.
pub fn base_pt<const P: i32, const T: i32>(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.power = Some(P);
    chars.toughness = Some(T);
}

/// "... spells you cast" as a `CardDef::flash_rules` entry or a `SpellAlternative::applies`, asked as a spell is about to be cast
/// (CR 601.3, 601.2b): every spell the source's controller casts, from whatever zone and of whatever type, and no opponent's.
/// High Fae Trickster ("you may cast spells as though they had flash"), Leyline of Mutation and Conspiracy Unraveler (an
/// alternative cost "for spells you cast") print it.
pub fn spells_you_cast(_: &dyn Query, asker: &Asker, _: ObjectId, caster: PlayerId) -> bool {
    caster == asker.controller
}

/// "You may cast creature spells as though they had flash" (CR 702.8a, 601.3) as a `CardDef::flash_rules` entry: each creature spell
/// the source's controller casts, from whatever zone, judged as the card that would be cast; a noncreature spell is not affected and
/// no opponent's spell is. Prophet of Kruphix and Vivien, Champion of the Wilds print it, and "each creature spell you cast" has
/// emerge by it, as a `SpellAlternative::applies` (Herigast, Erupting Nullkite).
pub fn creature_spells_you_cast(q: &dyn Query, asker: &Asker, card: ObjectId, caster: PlayerId) -> bool {
    caster == asker.controller && q.chars(card).is(CardType::Creature)
}

/// "Your opponents can't cast spells with the chosen name" (CR 101.2, 601.3) as a `CardDef::spell_rules` entry: a spell cast by a
/// player other than the permanent's controller is barred when it, as it would be cast, has the name (`library::object_has_name`),
/// so half of a split card is judged by its own name and a face-down spell has none (CR 708.2a). With no name chosen it stops
/// nothing. Gideon's Intervention and Alhammarret, High Arbiter print it.
pub fn opponents_cant_cast_the_chosen_name(q: &dyn Query, asker: &Asker, caster: PlayerId, spell: ObjectId) -> bool {
    let Some(name) = q.state().chosen_card(q.linked_to(asker)) else { return true };
    caster == asker.controller || !crate::library::object_has_name(q, spell, name)
}

/// "Spells you cast" (CR 601.2i, 707.10): `affected` is a spell on the stack that was cast, from the zone it was cast from
/// (a copy of a spell was cast from none, CR 707.10; a copy of a card that was cast, a prepare spell's, CR 707.12, 723.3c,
/// is a spell cast), and its controller is `source`'s controller. It is one from the moment it is put on the stack (CR 601.2a),
/// as it is cast and before the item is on the stack (an optional cost announced for it, CR 601.2b, is offered by the abilities
/// it has then). Thrumming Stone and Ral, Crackling Wit's emblem grant their abilities to such spells; Maelstrom Nexus, Rain of
/// Riches, Abaddon the Despoiler, Wildsear, Scouring Maw and Flamekin Herald give cascade to some of them.
pub fn spell_you_cast(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId) -> bool {
    let s = view.state();
    let obj = s.obj(affected);
    let mine = s.obj(source).controller;
    obj.zone.is(ZoneKind::Stack)
        && obj.cast_from.is_some()
        && match s.stack.iter().find(|i| i.kind == StackKind::Spell && i.object == affected) {
            Some(item) => item.controller == mine,
            None => obj.controller == mine,
        }
}

/// "Instant and sorcery spells you cast" (CR 601.2i, 707.10): `spell_you_cast` whose characteristics, as it is on the stack, are
/// an instant's or a sorcery's. Ral, Crackling Wit's emblem and Prismari, the Inspiration grant storm to such spells.
pub fn instant_or_sorcery_spell_you_cast(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, chars: &Chars) -> bool {
    (chars.is(CardType::Instant) || chars.is(CardType::Sorcery)) && spell_you_cast(view, source, affected)
}

/// "The first [kind] spell you cast each turn" of a static ability that gives it something (CR 611.3a, 601.2i): `affected`, a
/// `spell_you_cast` the caller has found to be of the kind, is the first of that kind its controller cast this turn. `kind` judges
/// an earlier cast as it was cast (`supertypes_as_cast`), and the casts made before `source` came to the battlefield count. While it
/// is being cast the spell is in no history yet, so it is the first if no other is there; it stays the first once a later
/// spell is cast. `cost_reduction::first_spell_you_cast_this_turn` asks the same of a cost. Elda, Conjurer of Spectacle and The
/// Twelfth Doctor print it.
pub fn first_such_spell_you_cast_this_turn(
    view: &dyn LayerQuery,
    source: ObjectId,
    affected: ObjectId,
    kind: fn(&dyn LayerQuery, &Cast, PlayerId) -> bool,
) -> bool {
    let mine = view.state().obj(source).controller;
    spell_you_cast(view, source, affected)
        && view.history().casts_by(mine).find(|cast| kind(view, cast, mine)).is_none_or(|cast| cast.spell == affected)
}

/// The supertypes a spell had as it became cast (CR 601.2i, 205.4a), from its last-known row, for a static ability's layer
/// function, which has no `Query` for `Cast::chars`.
pub fn supertypes_as_cast(view: &dyn LayerQuery, cast: &Cast) -> Supertypes {
    let s = view.state();
    let item = s.stack.iter().rev().find(|i| i.kind == StackKind::Spell && i.object == cast.spell).or_else(|| s.left_stack(cast.spell));
    item.and_then(|i| s.last_known.get(i.cast_known as usize)).map_or(Supertypes::default(), |row| row.supertypes)
}

/// "Activated abilities of sources with the chosen name can't be activated unless they're mana abilities." (CR 602.5, 605.1a) as a
/// `CardDef::activation_rules` entry: a source is anything with the name (`library::object_has_name`), in any zone it has the
/// ability in. It binds every player, the permanent's controller too; with no name chosen it stops nothing. Petrified Hamlet (a
/// land card name) and Sorcerous Spyglass (any card name) print it.
pub fn chosen_name_activations_barred(q: &dyn Query, asker: &Asker, _: PlayerId, source: ObjectId, def: &ActivatedDef) -> bool {
    def.is_mana_ability() || !q.state().chosen_card(q.linked_to(asker)).is_some_and(|name| crate::library::object_has_name(q, source, name))
}

/// The spell's name, as it would be cast, is the name of a card exiled with the ability's source (CR 201.2a, 607.2a), judged as the
/// card is in exile (a split card has both names, CR 709.4b). Nothing exiled, nothing named. Exclusion Ritual and Circu, Dimir
/// Lobotomist name exiled cards this way.
pub fn spell_named_as_a_card_exiled_with(q: &dyn Query, asker: &Asker, spell: ObjectId) -> bool {
    let name = q.chars(spell).name;
    q.exiled_with(q.linked_to(asker)).iter().any(|&card| crate::library::object_names(q, card).contains(&name))
}

/// "Your opponents can't cast spells with the same name as [a card exiled with this]" (CR 101.2, 601.3, 607.2a) as a
/// `CardDef::spell_rules` entry: only the controller's opponents are stopped, whoever owned the card, and the spell is judged by
/// its name as it would be cast. Circu, Dimir Lobotomist prints it.
pub fn opponents_cant_cast_spells_named_as_exiled_card(q: &dyn Query, asker: &Asker, player: PlayerId, spell: ObjectId) -> bool {
    !q.state().opponents(asker.controller).any(|p| p == player) || !spell_named_as_a_card_exiled_with(q, asker, spell)
}

/// "Has all activated abilities of [these cards]" (CR 602.1, 613.1f), a layer-6 apply: each activated ability each of
/// `cards` prints, in order, the affected object's own as written, so it is the ability's source and "this [card]" means it
/// (CR 113.7, the Locus of Enlightenment ruling). A special action is no ability (CR 116.2). The same ability twice is two
/// abilities (CR 602.5c). Agatha's Soul Cauldron (the creature cards exiled with it) and Locus of Enlightenment (the exiled
/// cards used to craft it) grant them.
pub fn grant_activated_abilities_of(view: &dyn LayerQuery, cards: &[CardId], chars: &mut Chars) {
    grant_activated_from(view, cards.iter().map(|&card| (ObjectId::NONE, card)), chars);
}

/// Activated abilities of particular cards. Unlike a list of definitions, physical donors retain their identity
/// when a different donor leaves and the abilities move into earlier slots (CR 113.2c, 602.5c). A land card with a basic land
/// type has that type's mana ability (CR 305.6) as an object, though its card prints none, so it gives that too, after the
/// printed ones, in WUBRG order. Agatha's Soul Cauldron, Necrotic Ooze, Territory Forge and Thranduil grant them this way.
pub fn grant_activated_abilities_from(view: &dyn LayerQuery, cards: &[(ObjectId, CardId)], chars: &mut Chars) {
    grant_activated_from(view, cards.iter().copied(), chars);
}

/// "Has all activated abilities of the exiled card" / "of all cards exiled with it" (CR 602.1, 607.2a, 613.1f), a layer-6 apply: each
/// ability of each card still exiled with the source is the source's own as written, so "this artifact" in it means the source (the
/// rulings), and an exiled basic land's mana ability (CR 305.6) is one of them. Territory Forge and Myr Welder print it.
pub fn has_activated_abilities_of_cards_exiled_with_it(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let exiled = view.exiled_with(view.linked_to(source));
    let cards: Vec<_> = exiled.iter().map(|&c| (c, view.state().obj(c).card)).collect();
    grant_activated_abilities_from(view, &cards, chars);
}

/// "... have all activated abilities of all creature cards exiled with [this]" (CR 602.1, 607.2a, 613.1f), a layer-6 apply: each
/// activated ability of each creature card still exiled with the source by its linked ability is the affected object's own as
/// written, so it is the ability's source and "this creature" means it (CR 113.7). A noncreature card exiled the same way gives
/// nothing; a creature card is one that is a creature in exile, as Grist, the Hunger Tide is (its ruling), not one
/// whose printed types say so. The same ability twice is two abilities (CR 602.5c). Agatha's Soul Cauldron (creatures with
/// +1/+1 counters) and Hazel's Brewmaster (Foods) print it.
pub fn has_activated_abilities_of_creature_cards_exiled_with_it(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let cards: Vec<_> = view
        .exiled_with(view.linked_to(source))
        .into_iter()
        .filter(|&c| view.chars(c).is(CardType::Creature))
        .map(|c| (c, view.state().obj(c).card))
        .collect();
    grant_activated_abilities_from(view, &cards, chars);
}

/// "As long as the top card of your library is a [kind of] card, this creature has all activated abilities of that card"
/// (CR 604.1, 613.1f), a layer-6 apply; `is_that_kind` judges the card as the layers made it. It is the card the controller's
/// library is played with revealed, so the source needs a "play with the top card of your library revealed" rule: a new top card is
/// not revealed until the spell being cast, or the ability being activated, has been (CR 401.5), and until then the source has none
/// of its abilities (Conspicuous Snoop's ruling). The one revealed may also just have left, as the spell being cast. The abilities
/// are the source's own, as `grant_activated_abilities_from` gives them, so an ability that names that card means the source.
/// Conspicuous Snoop (a Goblin card) and Skill Borrower (an artifact or creature card) print it.
pub fn has_activated_abilities_of_revealed_library_top(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars, is_that_kind: impl Fn(&Chars) -> bool) {
    let s = view.state();
    let controller = view.controller(source);
    let cards: Vec<_> = s
        .player(controller)
        .revealed_library_top
        .filter(|&top| s.library_top(controller) == Some(top))
        .map(|top| (top, view.chars(top)))
        .filter(|(_, card)| is_that_kind(card))
        .map(|(top, card)| (top, card.card))
        .into_iter()
        .collect();
    grant_activated_abilities_from(view, &cards, chars);
}

/// "Has all activated and triggered abilities of [the card]" (CR 602.1, 603.1, 613.1f), a layer-6 apply for the one card `donor`: its
/// activated abilities as `grant_activated_abilities_from` gives them, then each triggered ability it prints, as written, each lent with
/// the card as its donor (CR 113.2c). Koh, the Face Stealer (the last chosen card) and Idris, Soul of the TARDIS (the exiled card)
/// print it.
pub fn grant_activated_and_triggered_abilities_from(view: &dyn LayerQuery, donor: ObjectId, chars: &mut Chars) {
    let card = view.state().obj(donor).card;
    grant_activated_abilities_from(view, &[(donor, card)], chars);
    for (index, ability) in view.cards().get(card).abilities.iter().enumerate() {
        if matches!(ability, AbilityDef::Triggered(_)) {
            chars.grant_ability_from(AbilityRef { card, index: index as u8 }, donor);
        }
    }
}

/// "Has all activated abilities of [these battlefield permanents]" (CR 613.1f, layer 6), in battlefield order: the abilities each
/// permanent has now - printed, or given by an effect before this one (`view.chars`), not its card's printed ones - except a
/// special action (CR 116.2), each lent with its physical donor, which `AbilityInstance::acquisition.lent_by` (CR 609.4b) and the
/// limits kept for each donor depend on. The same ability from two permanents is two abilities (CR 113.2c). `from` is asked first,
/// of the object alone (a controller test), so the characteristics of the permanents it rejects are never worked out; `donates` is
/// then asked of the characteristics. Drana and Linvala (creatures a player other than its controller controls) and Marvin,
/// Murderous Mimic (other-named creatures its controller controls) grant them.
pub fn grant_activated_abilities_of_permanents(view: &dyn LayerQuery, chars: &mut Chars, from: impl Fn(ObjectId) -> bool, donates: impl Fn(&Chars) -> bool) {
    grant_abilities_of_permanents(view, chars, from, donates, |ability| !ability.special_action);
}

/// `grant_activated_abilities_of_permanents` "except mana abilities" (CR 605.1a): each of those permanents' other activated
/// abilities. Sharkey, Tyrant of the Shire grants them (lands a player other than its controller controls).
pub fn grant_nonmana_activated_abilities_of_permanents(view: &dyn LayerQuery, chars: &mut Chars, from: impl Fn(ObjectId) -> bool, donates: impl Fn(&Chars) -> bool) {
    grant_abilities_of_permanents(view, chars, from, donates, |ability| !ability.special_action && !ability.is_mana_ability());
}

/// "Has all loyalty abilities of [these battlefield permanents]" (CR 613.1f, layer 6, 606.1): `grant_activated_abilities_of_permanents`
/// for the abilities whose cost is a loyalty symbol, those permanents' other activated abilities left to them. Each is the
/// source's own, paid with its loyalty counters, and CR 606.3 still allows it one loyalty ability a turn. Nicol Bolas, Dragon-God
/// prints it of all other planeswalkers.
pub fn grant_loyalty_abilities_of_permanents(view: &dyn LayerQuery, chars: &mut Chars, from: impl Fn(ObjectId) -> bool, donates: impl Fn(&Chars) -> bool) {
    grant_abilities_of_permanents(view, chars, from, donates, ActivatedDef::is_loyalty_ability);
}

/// The activated abilities `lends` accepts of each battlefield permanent `from` and `donates` accept: what the grants of activated
/// and of loyalty abilities share.
fn grant_abilities_of_permanents(view: &dyn LayerQuery, chars: &mut Chars, from: impl Fn(ObjectId) -> bool, donates: impl Fn(&Chars) -> bool, lends: impl Fn(&ActivatedDef) -> bool) {
    for &id in view.state().battlefield() {
        if !from(id) {
            continue;
        }
        let donor = view.chars(id);
        if !donates(&donor) {
            continue;
        }
        for ability in donor.abilities() {
            if matches!(view.cards().ability(ability), AbilityDef::Activated(a) if lends(a)) {
                chars.grant_ability_from(ability, id);
            }
        }
    }
}

fn grant_activated_from(view: &dyn LayerQuery, cards: impl Iterator<Item = (ObjectId, CardId)>, chars: &mut Chars) {
    for (donor, card) in cards {
        for (index, ability) in view.cards().get(card).abilities.iter().enumerate() {
            if !matches!(ability, AbilityDef::Activated(a) if !a.special_action) {
                continue;
            }
            chars.grant_ability_from(AbilityRef { card, index: index as u8 }, donor);
        }
        if donor == ObjectId::NONE {
            continue;
        }
        let has = view.chars(donor);
        for (mana, land_type) in [(Mana::W, Subtype::Plains), (Mana::U, Subtype::Island), (Mana::B, Subtype::Swamp), (Mana::R, Subtype::Mountain), (Mana::G, Subtype::Forest)] {
            if has.has_subtype(land_type) {
                chars.grant_ability_from(AbilityRef { card: view.cards().intrinsic, index: mana as u8 }, donor);
            }
        }
    }
}

/// "Creature spells you cast have convoke" (CR 702.51a, 601.2f-h) as a `CardDef::grants_pay_with` entry: a creature spell
/// the source's controller casts, judged on the spell's characteristics as it is cast. The spell has convoke only while it
/// is cast and only while the source is on the battlefield with the ability (a static ability, CR 113.6); a noncreature
/// spell, and any spell an opponent casts, gets nothing. Eirdu, Carrier of Dawn and Dazzling Theater print it.
pub fn creature_spells_you_cast_have_convoke(q: &dyn Query, source: ObjectId, caster: PlayerId, spell: ObjectId) -> PayWith {
    if q.controller(source) == caster && q.chars(spell).is(CardType::Creature) {
        PayWith { convoke: true, ..PayWith::NONE }
    } else {
        PayWith::NONE
    }
}

/// "As long as you control your commander" (CR 903.3d, 613.1) for a lieutenant's static ability: a permanent on the battlefield
/// that is a commander (`Obj::commander`), owned by the source's controller and controlled by them as the layers have it so far.
/// Another player's commander doesn't count, nor yours under another player's control; one of two is enough (the lieutenant
/// rulings). `commander::you_control_your_commander` is the same question asked of a resolving ability. Skyhunter Strike Force
/// and Angelic Field Marshal print it.
pub fn you_control_your_commander_in_layers(q: &dyn LayerQuery, source: ObjectId) -> bool {
    let you = q.controller(source);
    q.state().battlefield().iter().any(|&id| {
        let obj = q.state().obj(id);
        obj.commander && obj.owner == you && q.controller(id) == you
    })
}

/// "Lieutenant — As long as you control your commander, this creature ..." (CR 903.3d, 613.1) as `StaticDef::affects`: `itself` while
/// `you_control_your_commander_in_layers`. Angelic Field Marshal, Stormsurge Kraken and Tyrant's Familiar print it.
pub fn itself_while_you_control_your_commander(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    itself(q, source, affected, so_far) && you_control_your_commander_in_layers(q, source)
}

/// "Commander creatures you own" (CR 903.3, 108.3, 613.1f) as `StaticDef::affects`: a commander that the earlier layers left a creature,
/// whoever controls it. Popular Entertainer and Shameless Charlatan print it.
pub fn commander_creatures_you_own(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let object = q.state().obj(affected);
    so_far.is(CardType::Creature) && object.commander && object.owner == q.controller(source)
}

/// "Has [an ability]" (CR 113.6, 613.1f) for the card's delayed ability number 0: a static ability that gives the objects it
/// affects the ability the card lists first in `delayed` (the card the ability is printed on as the source has it now: the face
/// showing, the card it copies, or a merged permanent's component's card, `LayerQuery::text_of`).
/// Astrologian's Planisphere, Decaying Soil, Deconstruction Hammer, Footfall Crater, Hexing Squelcher, Innkeeper's Talent,
/// Kaldra Compleat, Lavaspur Boots, Nadu, Paradise Mantle, Petrified Hamlet, Quicksilver Dagger, Sheltered by Ghosts, Thorin
/// Oakenshield and Thrumming Stone grant theirs this way; Maelstrom Nexus, Rain of Riches, Abaddon the Despoiler, Wildsear,
/// Flamekin Herald and Bloodbraid Marauder grant cascade.
pub fn grant_delayed_ability(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let card = view.text_of(source);
    if let Some(slot) = chars.abilities.iter().position(|a| a.is_none()) {
        chars.abilities[slot] = Some(AbilityRef::delayed(card, 0));
    }
}

/// "... with '[an ability]' and loses all [other] abilities" (CR 613.1f, layer 6): what it affects loses all abilities, then has the
/// card's delayed ability number 0 (`grant_delayed_ability`), which is therefore not lost with the rest. The two are one part of the
/// effect: a grant written as a static ability of its own beside `loses_all_abilities` is a second effect, lost with the source's
/// abilities where the effect that began in an earlier layer goes on (CR 613.6). Imprisoned in the Moon, Sugar Coat, In Too Deep and
/// Honest Work print it.
pub const fn loses_all_abilities_and_has_a_delayed_one(affects: StaticAffects, text: &'static str) -> StaticDef {
    StaticDef { apply: lose_all_abilities_and_have_a_delayed_one, ..loses_all_abilities(affects, text) }
}

fn lose_all_abilities_and_have_a_delayed_one(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    chars.lose_all_abilities();
    grant_delayed_ability(view, source, chars);
}

/// "Creatures can't attack you unless their controller pays {N} for each creature they control that's attacking you" (CR
/// 508.1d, 508.1h) as a `CardDef::attack_costs` entry: each creature attacking the source's controller costs {N} to
/// declare; one attacking a planeswalker they control or a battle they protect costs nothing (the rulings: "a creature that
/// can't attack you can still attack a planeswalker you control"). Ghostly Prison, Propaganda and Windborn Muse print it
/// with {2}; Dáin, Lord of the Iron Hills with {1}, while its controller has an enduring story.
pub fn attacking_you_costs<const N: u8>(_: &dyn Query, asker: &Asker, _: ObjectId, target: Target) -> Option<ManaCost> {
    (target == Target::Player(asker.controller)).then_some(ManaCost { generic: N as u32, ..ManaCost::ZERO })
}

/// "Creatures can't attack you or planeswalkers you control unless their controller pays {N} for each of those creatures"
/// (CR 508.1d, 508.1h) as a `CardDef::attack_costs` entry: each creature attacking the source's controller or a planeswalker
/// they control costs {N} to declare; one attacking a battle costs nothing. Baird, Steward of Argive and Archon of
/// Absolution print it with {1}.
pub fn attacking_you_or_your_planeswalkers_costs<const N: u8>(q: &dyn Query, asker: &Asker, _: ObjectId, target: Target) -> Option<ManaCost> {
    attacks_you_or_your_planeswalker(q, asker, target).then_some(ManaCost { generic: N as u32, ..ManaCost::ZERO })
}

/// The permanent whose activated ability a cost change of the source's controller is asked about (CR 601.2f, 602.2b): the ability
/// is one of a permanent on the battlefield that its controller controls, activated by that player. Never a spell, nor a special action
/// (CR 116.1): only `Costed::Ability` is one. "Activated abilities of artifacts/creatures you control cost {N} less to activate"
/// (Forensic Gadgeteer, Agatha of the Vile Cauldron) judge what kind of permanent it is next.
pub fn permanent_whose_ability_you_activate(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed) -> Option<ObjectId> {
    let Costed::Ability(permanent, ..) = costed else { return None };
    let you = q.controller(source);
    (player == you && q.controller(permanent) == you && q.is_on_battlefield(permanent)).then_some(permanent)
}

/// Whether an attack on `target` is one on "you or planeswalkers you control" of an attack cost (CR 508.1d) or an attack
/// restriction (CR 508.1c, `CardDef::attack_rules`): the source's controller, or a planeswalker they control; never a
/// battle. Baird, Steward of Argive and Archon of Absolution ask it with {1} (`attacking_you_or_your_planeswalkers_costs`),
/// Norn's Annex with {W/P}; Sandwurm Convergence's "creatures with flying can't attack you or planeswalkers you control"
/// and the Vows' "enchanted creature ... can't attack you or planeswalkers you control" forbid such an attack.
pub fn attacks_you_or_your_planeswalker(q: &dyn Query, asker: &Asker, target: Target) -> bool {
    match target {
        Target::Player(p) => p == asker.controller,
        Target::Object(id) => q.chars(id).is(CardType::Planeswalker) && q.controller(id) == asker.controller,
        _ => false,
    }
}

/// "Enchanted creature can't attack you or planeswalkers you control" (CR 508.1c, 303.4) as a `CardDef::attack_rules` entry: false for
/// the creature the source enchants attacking the source's controller, whoever controls the creature, or a planeswalker they control. A
/// rule of the Aura's, no ability of the creature (CR 113.1a). The Vows (of Duty, Flight, Malice, Torment and Wildness) print it.
pub fn enchanted_creature_cant_attack_you_or_your_planeswalkers(q: &dyn Query, asker: &Asker, attacker: ObjectId, at: Target) -> bool {
    q.attached_to(asker.source) != Some(attacker) || !attacks_you_or_your_planeswalker(q, asker, at)
}

/// "Artifacts and creatures entering don't cause abilities to trigger" (CR 603.2, 603.6a) as a `CardDef::trigger_rules` entry:
/// an event that puts an artifact or a creature onto the battlefield, judged as it is there (the continuous effects applied),
/// triggers no ability, the permanent's own enters abilities included. A land that is an artifact or a creature too stops a
/// landfall ability; one that is neither does not (the rulings' Tireless Tracker). Doorkeeper Thrull and Karn, Argent
/// Defender print it.
pub fn artifacts_and_creatures_entering_dont_trigger(q: &dyn Query, _: &Asker, event: &Event, _: &Triggering) -> bool {
    entering(event).is_some_and(|permanent| {
        let chars = q.chars(permanent);
        chars.is(CardType::Artifact) || chars.is(CardType::Creature)
    })
}

/// "Nonbasic lands ...": (Blood Moon, Magus of the Moon, Zhao, the Moon Slayer) every land without the basic supertype, judged as layers 1 to 3 left it (CR 205.4a, 613.1d).
pub fn nonbasic_land(_: &dyn LayerQuery, _: ObjectId, _: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Land) && !so_far.supertypes.basic
}

/// Set a land to the subtype named in the source's text (CR 305.7, 612.2). Evil Presence,
/// Spreading Seas, Harbinger of the Seas, Blood Moon and Magus of the Moon use this operation.
pub fn set_land_type<const SUBTYPE: u16>(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    if let Some(word) = subtype_word(view, source, SUBTYPE) {
        chars.set_land_subtypes(SubtypeSet::NONE.with(word));
    }
}

/// "Nonbasic lands are Mountains." (CR 305.7, 613.1d): Blood Moon and Magus of the Moon print it. Applied in layer 4 to
/// every nonbasic land, whoever controls it, it goes on applying when its source loses its abilities in layer 6 (CR 613.6,
/// Magus of the Moon's ruling), and a land with an ability of its own that changes land types (Urborg) loses that ability
/// to it first (CR 613.8a, `sets_land_subtypes`).
pub const NONBASIC_LANDS_ARE_MOUNTAINS: StaticDef = sets_land_subtypes(nonbasic_land, set_land_type::<{ crate::lands::sub(Subtype::Mountain) }>, "Nonbasic lands are Mountains.");

/// "... are every basic land type in addition to their other types" (CR 305.7, 205.1b, layer 4): the land keeps its land
/// types and rules text and gains Plains, Island, Swamp, Mountain and Forest, and with them each one's mana ability (CR
/// 305.6). "Every basic land type" names no basic land type, so no text-changing effect changes it (CR 612.2). Prismatic
/// Omen, Dryad of the Ilysian Grove and Leyline of the Guildpact print it, for `your_lands`.
pub fn every_basic_land_type(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    if chars.is(CardType::Land) {
        chars.subtypes = chars.subtypes.union(SubtypeSet::of(&[Subtype::Plains, Subtype::Island, Subtype::Swamp, Subtype::Mountain, Subtype::Forest]));
    }
}

/// "For each other creature on the battlefield that shares a creature type with it" (CR 205.3m, 613.4c): the other creatures,
/// any player's, with a creature type in common with `creature`, as the type-changing layers left them (read through the view as
/// the layer stands), each counted once however many types it shares; a changeling shares with every creature that has a
/// creature type, and a creature with none shares with nothing. Coat of Arms and Alpha Status print it.
pub fn other_creatures_sharing_a_creature_type(q: &dyn LayerQuery, creature: ObjectId) -> i32 {
    let mine = q.chars(creature).subtypes;
    q.state()
        .battlefield()
        .iter()
        .filter(|&&id| {
            let other = q.chars(id);
            id != creature && other.is(CardType::Creature) && shares_creature_type(mine, other.subtypes)
        })
        .count() as i32
}

/// "Shares a creature type with" (CR 205.3m): whether the two sets of subtypes have a creature type in common. A changeling
/// has every creature type, so it shares one with any creature that has one; an object with no creature type shares one with
/// nothing; land types and the other subtypes never count. Shared Animosity, Heirloom Blade, Winnowing, Coat of Arms and
/// prowl ask it - Coat of Arms for every pair of creatures on each layer pass, so it compares the sets word by word: `CREATURE_TYPES
/// minus (CREATURE_TYPES minus a)` is `a`'s creature types, and those meet `b` exactly when some creature type is in both.
pub fn shares_creature_type(a: SubtypeSet, b: SubtypeSet) -> bool {
    SubtypeSet::CREATURE_TYPES.minus(SubtypeSet::CREATURE_TYPES.minus(a)).intersects(b)
}

/// The card rule of a `PlayRule::LibraryTopSpells`: "you may cast [subtype] spells from the top of your library" (CR 601.3,
/// 205.3): the card on top as the spell it would be, its subtype read through the words of the text that gives the
/// permission (CR 612). Traveling Chocobo (Birds) and Hakoda, Selfless Commander (Allies) print it.
pub fn subtype_spell<const SUBTYPE: u16>(q: &dyn Query, asker: &Asker, card: ObjectId) -> bool {
    q.chars(card).has_subtype(crate::lands::word(q, asker.source, SUBTYPE))
}

/// "As long as this artifact is untapped, players can't untap more than ..." (CR 502.3, 611.3a) as the players an `UntapLimit` applies
/// to: every player while the source is untapped, its controller included. Static Orb and Winter Orb print it.
pub fn every_player_while_this_is_untapped(q: &dyn Query, asker: &Asker, _: PlayerId) -> bool {
    !q.obj(asker.source).tapped
}

/// "Each creature you control" of a static rule asked of one creature (an `Asker` rule: `CardDef::activate_as_though_haste`,
/// `damage_by_toughness`, `lethal_by_power`, `stations_by_toughness`, and `attacks_despite_defender` asked of every attack): a creature its source's controller controls,
/// the source included, read as it last existed if it has left. Shang-Chi, Master of Kung Fu and Tyvar, Jubilant Brawler
/// ("You may activate abilities of creatures you control as though those creatures had haste", CR 302.6), Assault Formation
/// (CR 510.1a), Felothar the Steadfast (both), Ghalta the Immovable (CR 702.3b) and
/// Zilortha, Strength Incarnate (CR 704.5g) print it.
pub fn creature_you_control(q: &dyn Query, asker: &Asker, creature: ObjectId) -> bool {
    q.controller(creature) == asker.controller && q.chars(creature).is(CardType::Creature)
}

/// "Creatures you control can attack as though they didn't have defender" (CR 702.3b, 609.4) as an `attacks_despite_defender` rule:
/// each `creature_you_control`, whatever it attacks. Ghalta the Immovable and Felothar the Steadfast print it.
pub fn creature_you_control_attacks_despite_defender(q: &dyn Query, asker: &Asker, creature: ObjectId, _: Target) -> bool {
    creature_you_control(q, asker, creature)
}

/// "As long as an artifact entered the battlefield under your control this turn, this creature can attack as though it didn't have
/// defender" (CR 702.3b, 609.4, 603.6a) as an `attacks_despite_defender` rule: only the source itself, whatever it attacks, and only
/// for an artifact that entered under its controller's control this turn - the history keeps each permanent as it entered, so one that
/// has since died or been stolen still counts and one an opponent controlled as it entered does not. It keeps defender for everything
/// else. Mechan Shieldmate and Shipwreck Sentry print it.
pub fn itself_attacks_despite_defender_after_an_artifact_entered(q: &dyn Query, asker: &Asker, creature: ObjectId, _: Target) -> bool {
    creature == asker.source && crate::history::artifact_entered_under_control_this_turn(q.history(), asker.controller)
}

/// "[This]'s power and toughness are each equal to your life total" (CR 613.4a, layer 7a, 604.3) as a characteristic-defining
/// ability's apply: the life total of the object's controller, read again each time the layers are asked, in every zone. A life
/// total below 0 is the power and toughness as it is (CR 107.1b). Serra Avatar and Ajani Goldmane's Avatar token print it.
pub fn power_and_toughness_are_your_life_total(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let life = q.state().player(q.controller(source)).life;
    chars.power = Some(life);
    chars.toughness = Some(life);
}

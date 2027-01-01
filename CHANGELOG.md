# Changelog

What's new in each Crake release, for the people using it. The newest is at the top.

<!-- How this file works (scripts/release-notes.sh, .github/workflows/release.yml):
     changes worth telling users go under "Unreleased" as they're made. To
     release, that heading becomes "## <version> (<YYYY-MM-DD>)", the version
     goes into Cargo.toml, packaging/nix/package.nix and packaging/arch/PKGBUILD,
     and the tag v<version> is pushed: the release workflow refuses a tag whose
     section is missing, and that section is the GitHub release's text. -->

## Unreleased

### New

- **Keep a host out of one tunnel.** With “Only what I list”, a tunnel has
  a second list now, “Never send through” and its name: what you put there
  goes direct even when the first list covers it, unless another tunnel
  takes it. It’s in Edit, under Routing. Typing `!` before a name in the
  first list puts it there too.

- **See why a name doesn’t work.** In Traffic, type any name or address
  into “Check a host”. Crake says which DNS server it asked and why, what
  came back and how long it took, whether the host answers, where it goes,
  and what to do if it doesn’t work. “Copy this result” has what a
  tunnel’s IT needs. A check learns nothing and isn’t written to the log.

### Better

- **See what may go through a tunnel, right above its hosts.** Its list
  was at the end of the window. “Change the list…” opens it, and “Forget
  all…” now stands beside how long Crake keeps a learned host.

- **See every name a host goes by.** Several names can share one address,
  and a tunnel’s list showed only one of them. “and 2 more” beside it
  opens the rest. A host Crake saw no name for now says so.

- **Easier to see what can be clicked.** Every tab in a tunnel’s window
  and in Traffic has a line under it, stronger when you point at it.
  “Details” in a tunnel’s window is a button, Traffic’s close button is
  last on Windows and Linux, and Diagnostics shows its sample report
  beside “Save report…”.

- **Missed a notification?** Open the tray to choose which company a short
  name means, answer whether to send a host through a tunnel, sign in
  again or see what a lost connection affects.

- **Keep names out of notifications.** Choose “Hide names in
  notifications” in Settings → General, and alerts name no host, address
  or tunnel, on the lock screen either. The tray has the details.

- **The retry arrows turn while Crake reconnects.** They stay still
  if you prefer reduced motion.

- **Scrollbars stay clear of the text.** They stand in the margin beside a
  list, and nothing moves when they appear. A long list in Traffic ends
  in the middle of a row, so you can see there’s more.

- **See which hosts Crake sent through a tunnel in Traffic.** They carry
  the same two strokes as in the tray and the log. In the log, the arrow
  of an undone route now grows out of the day’s line.

- **Find a setting by name, and see what it would do.** Search Settings,
  then look at an example with another value: who would see a site’s
  name, or when Crake would try a tunnel. Your setting stays as it is.

- **See why a host took the tunnel.** Open a log entry to compare the
  direct and tunnel attempts. Repeated misses stay together. You can
  review the day’s matching entries before copying them for helpdesk.

- **See where sign-in stopped.** Crake shows which step needs you and
  lets you review the helpdesk report and hide names and addresses
  before copying it. Tick “Remember the password” to save a new one.
  When the gateway doesn’t answer, the cross stands at its gate.

- **Follow a tunnel’s connection.** Tunnel detail shows the path from
  your computer to the gateway and the network beyond it. Pick a mark
  in the traffic chart to find the host and open its entry in the log.

- **Start with the gateway in New tunnel.** Paste its address and Crake
  suggests a name you can change. Crake can recognise AnyConnect and
  ocserv. For other gateways, search by app or protocol to see what
  you’ll need before you choose.

- **Check a host in Traffic.** Choose a tunnel or Direct to see its
  connections. Pick a host to see how Crake chose its route. Details
  still shows the addresses, connection times and rules.

- **Follow a decision from the tray.** Point at the last hour to see which
  decision goes with a mark, or use the arrow keys and press Enter to open
  the log there. Click a tunnel’s name to see its details.
- **Retry a lost connection from the tray.** Choose “Try now” beside
  the notice while Crake is trying to reconnect.
- **Buttons change colour gently as you point at them.** In Traffic and New
  tunnel, you can close a list or setting while it’s still opening. With
  reduced motion, changes appear at once.

### Fixed

- **No connection is left behind when Crake's service crashes.** If the
  service was killed, on a Mac above all, the VPN program it had started
  could stay signed in beside the next one. The service now ends what it
  left as it starts again. On Windows it ends together with the service.

- **Quitting Crake ends a tunnel through a container or virtual machine.**
  It went on by itself, with Crake’s helper still in there. Restarting
  Crake after an update brings it back.

- **Names you listed keep working when the network’s DNS doesn’t answer.**
  On Windows and macOS, a few unanswered questions, even about one broken
  name, made Crake step aside, and for two minutes your own names didn’t
  resolve. Now it steps aside only when the network’s DNS is silent, and
  names you listed or added still go through their tunnels.

- **A name works as soon as you list it.** After you changed what a tunnel
  carries, a name that had failed before went on failing for minutes. A
  host tried by its address a moment too early waited up to ten.

- **“Never send through a tunnel” works at once.** A host already going
  through a tunnel stayed in it after you put it on the list. It goes
  direct now, and so does one you pinned or added: that stays saved, and
  works again once you take it off the list.

- **An odd certificate can’t close Crake.** Typing the address of a gateway
  whose certificate ends on a date that doesn’t exist could crash the app.
- **A gateway you trusted isn’t asked about twice.** Crake now knows it’s
  the same gateway with “https://” in front of its address and without.
- **A host could go direct while changing tunnels.** Moving hosts between
  tunnels, Undo and Redo are temporarily unavailable on Linux, macOS and
  Windows. Older apps may still offer these actions. Crake refuses them
  and leaves the current routes in place.
- **Crake tells you when it can’t save a host change.** Check the hosts
  in each tunnel if an earlier change didn’t work as expected.

- **Routed hosts have their familiar mark again.** The two strokes are
  equally wide and stand on the same line in the tray, charts, log and Settings.

- **Two security fixes for reading network packets.** Crake now uses
  etherparse 0.21.2. They fix how the library reads address
  requests and joins fragments of a packet.
- **A security fix for how Crake’s parts talk to each other.** On Linux,
  another program on the computer could send a message that cut Crake’s
  service off from the app until it restarted, or made it use up to 3 GB of
  memory. Crake now uses zbus 5.19.2 and 6.11.0, and zvariant 5.15.2, which
  fix both.
- **Crake installs on Arch Linux again.** Arch no longer offers the
  `gcc-libs` package Crake asked for. Crake now asks for `libgcc`, the part
  it uses.

- **Two security fixes in libraries Crake is built on.** zbus 6.12.0 and
  5.19.3, which Crake’s parts talk through, fix a way to make a service
  stop answering; Crake’s own never did what it takes. zgvariant 2.1.0,
  used with the keyring on Linux, no longer crashes or fills the memory on
  malformed data.

### Underneath

- **The libraries Crake is built on are up to date.** jiff 1.1.1 tells the
  time in the log, tray-icon 0.29.0 and windows-sys 0.101.0 talk to macOS
  and Windows, and tokio, rustls and nine more got smaller updates.
  Nothing changes in how Crake works.

## 0.22.5 (2026-12-14)

### Better

- **What changes in a window fades instead of jumping.** A tunnel's name and state, the dot by
  "Crake", a ticked box, Copy turning to Copied, the steps of a sign-in and of New tunnel ease to
  their new look in a fifth of a second. A host you forget folds away, so the ones under it move up
  instead of jumping. What you select still answers at once.

### Fixed

- **A network's own DNS server never goes through a tunnel.** When one of them didn't answer and a
  tunnel reached it, Crake sent it that way; if it refused to answer from there, no website could be
  found until you pressed Undo.
- **On a Mac and Windows, a DNS server that refuses no longer stops the others.** Crake passed its
  refusal on as the answer; it asks the network's next server now.
- **A slow moment of a company's DNS no longer hides its names.** When a name only a tunnel knows
  wasn't answered in 0.8 seconds, apps were told it doesn't exist, and a Mac kept believing that
  for over a minute. Crake waits up to 2 seconds now, and its log says when a tunnel's DNS didn't
  answer.
- **Crake holds still when your system asks for less motion.** It followed GNOME's setting only. On
  a Mac (Reduce motion) and on Windows (Animation effects) it moved whatever you had chosen.
- **"Say nothing" is kept for questions too.** With it chosen in Settings, a host waiting for your
  decision ("Ask me first") and another tunnel that answered too still sent a notification. They
  wait in the panel now, with their buttons.
- **A notification that another tunnel answered too names the one you keep.** Its button said "Keep
  it"; it says "Keep ACME" now, as the panel does.

## 0.22.4 (2026-12-10)

### Fixed

- **On a Mac, an OpenVPN tunnel that comes back by itself after a dropped connection finds its names
  again.** It could come back on another network device, and Crake kept asking through the old one,
  which was gone: every name under the company’s domains failed until Crake was restarted. Switching
  the tunnel off and on didn’t help.
- **A company’s name that also has a public address goes through the tunnel again sooner.** When
  the company’s address for it didn’t answer through the tunnel just then, Crake let the public one
  stand for 5 minutes, and the system could keep it for hours (it’s often a sign-in page outside,
  where an internal service’s port isn’t open). Crake now checks again after a minute, and the system
  keeps the public answer no longer than Crake waits.
- **On a Mac, shutting down or restarting no longer waits on Crake.** Leaving, Crake kept trying to
  give the Mac its DNS servers back after macOS had already closed its network settings, for 5
  seconds, until macOS stopped it. It tries once now; the next start puts back anything left.

### Underneath

- **serde 1.0.230, which reads and writes Crake's settings and log.** Its authors withdrew the
  version Crake was built with; the new one changes nothing you'd notice.

## 0.22.3 (2026-12-08)

### Fixed

- **On Windows, a host Crake already sends through an OpenVPN tunnel works again after switching the
  tunnel off and on.** Its route could point at the address Windows gives the tunnel for a moment
  before its own, which never answers, so the company’s pages didn’t load at all.
- **A name only your company’s DNS knows is found even when one question to it is lost.** Crake asked
  once and waited; now it asks again within the same wait, as other DNS clients do.

## 0.22.2 (2026-12-07)

### Fixed

- **A page you open as the browser says you’re signed in loads once the tunnel is up, on Windows and
  macOS.** The tunnel comes up a few seconds after the sign-in page says so; until then Crake kept
  the tunnel’s names private by turning the question down at once, and the browser said it couldn’t
  reach the page. Now the question waits, up to ten seconds, for the tunnel being switched on.
- **New tunnel finds an AnyConnect gateway on Windows in a second, not about ten.** Reading when the
  gateway’s certificate runs out, Crake waited for more from the gateway, which sent nothing more.

## 0.22.1 (2026-12-07)

### Fixed

- **A new OpenVPN tunnel on Windows gets to its sign-in 10 seconds sooner.** When its profile rules
  out data channel offload, Crake starts openvpn again without it; it waited 10 seconds for the first
  openvpn to stop, which it never did on its own at that point.
- **A page you open as soon as a tunnel connects loads, on Windows and macOS, rather than saying it
  can’t be found.** Some gateways pass nothing for a few seconds after a browser sign-in (one took
  12 seconds). For the first 30 seconds after a tunnel connects, Crake keeps asking the tunnel’s DNS
  until it answers, instead of giving up after three seconds.
- **A security fix in serde_json, which Crake uses to read JSON.** Version 1.0.157 fixes a crafted
  piece of JSON that could use up the stack, and one way of reading JSON that skipped its checks.
  Crake reads JSON only from its own service and Crake’s own website, and doesn’t use that way.

### Changed

- **Crake’s publisher reads Dorhawk Software.** Windows’ Installed apps showed dorhawk.software, the
  website’s address; the Mac’s About and the Linux packages now say Dorhawk Software too.

## 0.22.0 (2026-12-07)

### New

- **An OpenVPN profile from an address.** Where your IT team gives the profile as a link (one ending in
  .ovpn), New tunnel takes it from there: Import .ovpn… → An address…, paste it, Import. Crake keeps
  its own copy, as of a file, and forgets the address, which may carry a one-time token; only https
  addresses, and nothing is fetched until you press Import. When the address answers with a sign-in
  page, Crake says so and offers your browser instead. On Linux, Crake’s packages now need curl.

### Fixed

- **Crake’s panel on Windows draws all of itself when it grows.** When a card appeared (such as the
  one after the first route), the panel could stop partway, with a white space below that took no
  clicks until the panel was closed and opened again.
- **Names only a tunnel knows resolve right after connecting on Windows, also where the network’s
  DNS answers over IPv6 only.** Crake asked only the network’s IPv4 DNS servers, took their silence for
  a network in trouble and stepped aside for two minutes at a time (seen in a Windows virtual machine
  on a Mac).

## 0.21.5 (2026-12-07)

### New

- **Uninstalling on Windows asks what to do with what Crake kept.** Keep your tunnels, their
  sign-ins and the log for when Crake is installed again (as before), or remove them too, so Crake
  starts afresh. Your IT department’s tunnels stay either way. For scripts: `uninstall.exe /S /PURGE`.

### Fixed

- **Crake on Windows remembers what you told it.** The certificates you trusted, the notices you
  closed and your choices in Settings were forgotten each time Crake started. They’re kept now.

## 0.21.4 (2026-12-06)

### Fixed

- **OpenVPN on Windows reaches hosts outside the tunnel’s own network.** Without data channel
  offload, a host Crake sent through the tunnel timed out: Windows waited for a neighbour that never
  answered. Crake now routes such hosts through the tunnel’s own network, as OpenVPN itself does.

## 0.21.3 (2026-12-06)

### Fixed

- **OpenVPN on Windows connects with a profile that rules out data channel offload.** A profile
  that allows an older cipher makes openvpn turn offload off by itself; Crake had already made its
  network adapter for offload, so openvpn stopped right after you signed in. Crake now notices at
  once and starts it again on the other adapter, before you’re asked to sign in.
- **Traffic’s numbers agree.** A destination showed its rate over the last twenty seconds while its
  way’s box showed the last few, so a while after a burst a site could read 702 KB/s under a box of
  21 KB/s. Every number now shows the last few seconds; the lists keep their calm order.

## 0.21.2 (2026-12-06)

### Better

- **A container’s client is easier to answer.** When Crake signs in through a client it doesn’t know,
  the window shows what the client said since your last answer, its question last in bold, in a box
  that keeps to its end. What came before is one press away. Until now it showed every line the
  client had said, and the question was hard to find among them.
- **A container’s client asks in Crake’s words.** When it asks for a password, a PIN or a username,
  the field says so instead of “Your answer”. A yes-or-no question gets Answer yes and Answer no,
  and openconnect’s question about a gateway’s certificate gets Trust it this time and Show the
  certificate. Type the answer yourself is always there for a question Crake read wrongly.

## 0.21.1 (2026-12-06)

### Fixed

- **A container’s sign-in window closes once its VPN is up.** A client that keeps running to hold its
  VPN, as openconnect does, left the window asking for an answer after the tunnel had connected. Now
  the window says it’s connected and goes, and the client keeps the VPN up in its container.

## 0.21.0 (2026-12-06)

### New

- **A VPN client in a container can be a tunnel.** When a company's VPN client runs in Docker
  (FortiClient with EMS, say), New tunnel → Choose the protocol yourself → Another machine lists your
  containers. Crake puts a small container of its own beside the one you choose, and sends through it
  only the hosts that need it, as with any tunnel; a stopped one is started when you switch the tunnel
  on. You sign in inside the container, with its own client: the tunnel connects once its VPN is up, and
  while that VPN is down what goes through it waits for it, never sent around it. The panel says which:
  “Waiting for you” with where to sign in, or “Its VPN is down”, and the container’s name ends the
  tunnel’s line. When the container stops, the panel and the Log say so, and the panel can start it
  again. Tunnel detail
  and Settings name the container, and that the company’s check sees it, not this computer; in
  Traffic the tunnel stands in a frame named after it, and Where things go says its hosts wait
  while its VPN is down or the container stopped, rather than “direct for now”. Not yet tried with Docker on a real Mac or Windows.
- **A VPN client in a virtual machine can be a tunnel too.** Another machine → A virtual machine lists
  the hosts of your ssh settings, those on this computer’s networks first, or takes a name or address.
  Crake asks the machine at once, over ssh as you and never with a password, and says what it runs. When
  ssh turns it away, Crake says why and gives the command that helps: `ssh-copy-id` for a key it doesn’t
  have yet, `ssh` once for a machine it hasn’t met, and so on. The machine runs Linux. Switched on
  before you sign in there, the tunnel waits for you; it then follows the VPN, a new address after the
  client reconnects included.
- **Crake can sign a container’s client in for you.** In New tunnel, give the command that connects
  the client in its container (`nbvpn connect`, say). When you switch the tunnel on, Crake runs it there
  and shows what the client says in its sign-in window, one question at a time; your answers are typed
  into the client, never kept or written anywhere. A password goes in as dots. Switch the tunnel off
  and the client in the container is stopped too, so its VPN doesn’t stay up there. Tried with
  openconnect in a container: it asks to trust the gateway, then your user and password, here. A client that signs in
  through a browser opens its page in yours (https pages only, one per sign-in), and the page’s answer
  goes back to the client in its container. The first time a page is on a host, Crake shows you the
  host and asks before it opens it; after that, pages there open at once. Edit lists those hosts, each
  with Forget. Leave the command empty and you sign in inside the container, as before. On Linux and
  macOS for now.
- **Crake says when a new version is out, with its panel closed too.** Where nothing else updates
  Crake, a notification says so the day Crake finds it, and once more a week later if it’s still not
  installed; then only the panel’s notice does. Not now stops both for that version, and “Tell me when
  there’s a new version” in Settings switches them off. Nothing is said while a tunnel connects or signs
  in: it waits until that’s done.
- **Crake downloads and installs a new version on a Mac and on Windows.** “Download and install” in the
  panel (or in Windows’ notification) fetches this computer’s installer from GitHub, with its progress in
  the panel, checks that it arrived whole against the release’s list of files, and then waits for
  “Install now”, which opens the installer; never while a tunnel connects or signs in. A Mac’s
  notification opens the panel when clicked; on Linux the button opens the version’s page. The
  installer Crake opens on Windows ticks “Open Crake”, so the new one starts by itself.

### Better

- **A browser sign-in names the page’s host.** The sign-in window says where the page it opened is,
  “on login.nordbank.example”, under “Waiting for you in Firefox”.

### Fixed

- **Crake’s notifications on Windows are Crake’s.** They said “Windows PowerShell”, with its icon; now
  they say Crake, with the bird, and Windows’ notification settings list Crake on its own.
- **An OpenVPN tunnel switched off just after it connected keeps your sign-in.** Switched on again, it
  asked for your password once more, though you keep your sign-in: the gateway’s token hadn’t been read
  yet when it was switched off.
- **A long name breaks only after a dot.** A host too long for its line could break after a hyphen
  (`nordbank-` above `group`), which read as two names; now it breaks after one of its dots.

### Underneath

- **A tunnel through another machine runs on ipstack’s newest code, ahead of its next release.** With
  its 1.0.1, an app that finishes sending before it reads the answer (`nc -N`, some older web clients)
  got nothing back through a container or a virtual machine. ipstack fixed that in November but hasn’t
  released it; Crake carries that code until ipstack 1.0.2 is out.

## 0.20.2 (2026-12-04)

### Better

- **A reason names the address one way.** “Only ACME’s DNS knows it, as 10.40.1.20” and “ACME’s DNS
  knows it as 10.40.1.20”, never in brackets in one line and in the sentence in the next.

### Fixed

- **The Windows installer no longer says it installs Wintun.** Its welcome page still named it, though
  0.20.1 had already left it out.

## 0.20.1 (2026-12-03)

### Underneath

- **On Windows, openconnect's tunnels use the TAP-Windows driver instead of Wintun.** It's the driver
  Crake already installs for OpenVPN, and the one openconnect itself recommends. Wintun is no longer in
  the installer, which lets the installer be signed by SignPath Foundation once they accept Crake.
  Nothing changes in how tunnels connect or route.

- **pin-project-lite is updated from 0.2.17 to 0.2.19.** Its 0.2.17 was withdrawn by its authors;
  nothing changes in how Crake works.

### Fixed

- **On Windows, IPv6 hosts answer through an OpenVPN tunnel that runs without offload.** Its adapter
  only answers for one fixed next hop, so Crake now routes IPv6 through that one.

## 0.20.0 (2026-12-02)

### New

- **Add hosts by a pattern.** In a tunnel's "Add a host", `*ppt*.acme.example` sends every name
  that fits it through the tunnel, like ppt-portal.acme.example or myppt2.acme.example. A `*` stands
  for one part of a name, `**` for any number of parts: `**.*ppt*.acme.example` also takes
  api.ppt-portal.acme.example.

### Better

- **The line under "Add a host" explains a star as you type it.** Type `*.acme.internal` and it says
  which names that takes (api.acme.internal, not eu.api.acme.internal) and what to write to take
  every name under acme.internal. When Crake can't take a pattern, it says what is missing, with the
  tunnel's own domain: "`*ppt*` needs a company's own domain after it, like `*ppt*.acme.internal`."
- **A pattern's row says which names it takes.** "acme.internal and every name under it", or "names
  that fit it, not names under them".

### Changed

- **`*.acme.example` means one part of a name, as `*` does everywhere.** It takes
  api.acme.example, not a.b.acme.example; `**.acme.example` takes acme.example and every name under
  it. What you had written with `*.` in front (hosts you added, your list of what never goes through a
  tunnel, a tunnel's "Only what I list") is rewritten as `**.`, so it keeps taking what it took, and
  the name itself too. An IT department's tunnel that says `*.` now means one part: Crake says so
  once in the log when it starts, with what IT can write instead (`**.`).

### Fixed

- **Traffic marks every name of a host Crake routed.** Two sites can share one address. When you
  opened the one Crake hadn't learned the address under, Traffic showed no mark beside it, in the
  picture and in Right now's Way. The mark now follows the address.

## 0.19.1 (2026-12-01)

### Better

- **"Find unknown names through your tunnels".** Settings, Names said "Ask every tunnel when a name
  is unknown", which read as asking all of them at once. Crake asks one after another until one
  knows the name. The setting now says so, and what switching it off costs: an internal name
  outside the list above it may not be found.
- **A report says how Crake is set.** A report (Settings, Diagnostics) now holds Settings' switches,
  what each tunnel takes, this computer's proxy and the other VPN clients that run, so whoever
  helps you needn't ask.

### Fixed

- **A company name found after a slow moment.** When a tunnel's DNS didn't answer in time, Crake
  took its silence for a no and didn't ask about that name for 5 minutes. It now asks again after
  5 seconds.
- **Internal names kept private sooner (Ubuntu 22.04).** When a tunnel was
  switched off, the system's DNS could refuse Crake's settings for a moment,
  and internal names could go to public DNS for up to 2 seconds. Crake now
  tries again every tenth of a second.
- **Traffic lists what goes through a tunnel (Mac, Windows).** A tunnel's speed moved, but no
  hosts stood under it and Right now listed only direct connections. They are there now, with
  their way.

## 0.19.0 (2026-12-01)

### New

- **A name you add stays through its tunnel.** "Add a host" used to send the addresses a name had
  at that moment; a site that keeps changing them soon went direct again. Crake now follows the
  name, and takes `*.acme.internal` for every name under it. What you added is in the Pinned tab
  until you forget it.

### Changed

- **The way out says what stays.** New tunnel's Cancel is now "Don’t add it", and the sign-in
  window's is "Don’t connect", the word its certificate question already used.
- **Settings → Privacy & log says who it means.** "It sends nothing to anyone, including the
  people who make it": Crake speaks as itself, not in its makers' voice.
- **The panel keeps to the line.** "What Crake did" is now drawn down one thin line, the day:
  a host Crake routed branches off it with the tick, one it left alone is a bar across, and one
  you undid returns. Traffic, Full log and Copy for helpdesk are one bar at the panel’s foot.
- **The log keeps to the line too.** Each day’s rows run down the same thin line as the panel’s,
  and a tunnel’s own event (connected, lost, back) is a dot on it that wears the tunnel’s name,
  where it used to say "System".
- **A tunnel’s window is calmer.** Its facts and its rule are no longer boxed, and its hosts stand
  without a line between each.
- **Settings is calmer.** Its rows stand on hairlines without boxes, each section has an icon of its
  own, a setting’s "?" opens its explanation in the row instead of over the next one, and Remove
  and Clear log ask in the row itself.
- **New tunnel is calmer.** Its steps are tabs, a finished one wears a check, and each question’s
  answers are one block of rows. While you edit a tunnel, the way out says "Don’t save".
- **Sign-in puts the main action first.** Continue or Try again comes first
  and Don't connect or Close after it; "Show" is a word in the password
  field, and what happened so far stands in one quiet block.
- **Traffic is drawn by tone.** The boxes lose their outlines, a direct
  connection has no mark, and the last five minutes stand taller.
- **Questions stand where they were asked.** Forget all offers "Keep them" first, and
  the profile editor's way out says "Close", then "Don't save" once you changed a line.
- **The panel's notices are quieter.** Crake's first route stands beside the
  line, Copy is a word, and "Keep it" on a notification says "Keep ACME".
- **Icons are one family.** Settings, a tunnel's policy, a pin, a host set by the
  gateway and the search lens are drawn like the tick.
- **Hosts and addresses stand out.** They are in mono inside Crake's sentences, the
  panel's legend says "left alone", and the log's filters wear their rows' marks.

### Better

- **Pin and Forget sit a little further apart.** In a tunnel's list of hosts, one is no longer
  pressed for the other. The log's "Show earlier days" is as tall as the buttons beside it.
- **On a Mac, Crake leaves macOS alone once its service is running.** It used to ask every two
  seconds whether the service may run, and macOS checked Crake's signature each time; now it
  asks once a minute while all is well, and still at once when something changes.
- **Staying signed in can be switched off for every way of signing in.** New tunnel showed the
  choice only for the browser, though Crake keeps the session with a password or a certificate too.
- **What's new reads more calmly.** Its lines are a little closer, and
  names and commands stand in their own typeface.
- **A code of six digits has a box for each.** Where the gateway says it is six
  digits; type it or paste it.
- **The log draws what happened.** Press a host Crake tried both ways and its row shows how the
  direct attempt went beside the tunnel’s answer, each with its time. From where a tunnel lost
  its gateway to where it came back, the day’s line is dotted.
- **Settings, closer to its design.** A name's remove cross is bigger, hosts in a sentence are in the fixed-width face, and a setting that can't be changed yet keeps its words readable.
- **The note about a missing tray icon copies its command as other notices do.** The command has a box of its own, with Copy beside it.
- **The host tabs stay where they are when you press one.** Their counts are easier to read too.
- **The open tab’s underline shows whole.** Half of it was covered. And New tunnel’s name field lines up with its group.
- **The log starts right under its chart.** An empty line held it down.
- **A host’s name stays on one line where it fits.** Sentences broke it after a dot. Sign-in’s sentences write it in mono too, as the rest of Crake.
- **The trust question names the gateway.** Its box starts with the gateway’s name, over the certificate’s fingerprint. In Settings, the choices a “?” explains stand out, and apostrophes are drawn as apostrophes.
- **A list is as wide as its box.** In New tunnel and Settings an open list could be narrower than what opened it.
- **A network in trouble is said more plainly.** When other hosts answer nowhere either, the log
  says so in a sentence that reads on from how this one failed.
- **“Add a host” says what it takes.** A line under it names the forms it knows, and when Crake
  can’t take what you typed, it says why right there and leaves your words in the field.
- **The mark you point at stands out.** In a chart, a thin line goes around it, and the dotted line
  stops above it; with several marks close together, it wasn't clear which one the sentence meant.
- **Traffic lists a destination once.** It says how many connections there are, and an arrow opens
  its addresses when it has several; the same name used to stand on row after row.

### Fixed

- **On a Mac, the window's buttons have more room.** Each header now keeps as much space after
  them as before them, so a window's title no longer sits close to the green button.
- **New tunnel's protocol list keeps its round corners.** The chosen protocol's tint showed square
  past the list's rounded corners, at the top with Detect automatically chosen and at the bottom
  with the last protocol.
- **A crash in a library Crake is built on can no longer be set off by a web address.** `url`,
  which reads web addresses for Crake's windows and its service, is updated to 2.5.9: an address
  made of many nested `blob:` parts could stop the program that read it (RUSTSEC-2026-0592).
- **"Crake’s first route." is said once, not every day.** After weeks of use the panel could say it
  again under the day’s first route, because Crake looked only at the part of the log it had
  open. Now it also looks at the hosts your tunnels already hold.
- **The bird on the empty panel stands between its grass.** The blades lay over its chest, and its base left the ground when it peeked out.
- **A removed tunnel’s window closes.** It stayed open, empty and see-through.
- **A certificate is always asked for.** New tunnel offered "System
  keyring" as a place to take a certificate from, asked for nothing and
  then connected without one. It offers a file or a smart card now; Crake
  still keeps the file’s copy in your keyring. A tunnel whose certificate
  isn’t there says so before it connects, with a button to choose it.
- **A Fortinet gateway’s heartbeats don’t fill the log.** Over UDP they were written every three
  seconds, three lines each, and a Diagnostics report had little else.
- **Copy for helpdesk dates other days.** Yesterday’s decisions, and a tunnel up since yesterday,
  had a time alone and read as today’s.
- **Fewer rings for hosts that work (macOS and Windows).** A connection its app closed itself, as
  browsers do with the ones they don’t need, was logged as “Refused directly”, for Google or
  1Password many times a day. Crake now tries the host directly first, and says nothing when it
  answers.
- **A pinned host keeps its way (macOS and Windows).** Pinning a host Crake had learned, or
  unpinning one, sent it direct until the tunnel was switched on again.
- **What Crake refuses is said where you did it.** The red sentence came under the panel's bar of
  buttons; it's over it now, below the switches.
- **A tunnel nothing went through says 0 KB.** It said 1 KB. A full tunnel no longer promises to learn
  something yet, and a tunnel that's still connecting has a grey dot, as in the panel.
- **A window on a Mac doesn't stretch its words as it grows.** For a moment the old drawing was
  pulled to the window's new size.
- **A long profile's name stays inside the sign-in window.** It ran past its edge.
- **Traffic doesn't say 0 connections when it can't list them.** The number comes once there is one.

### Underneath

- **The libraries Crake is built on are up to date.** On Linux, oo7 0.7, which keeps passwords in
  the GNOME keyring: if the keyring doesn't agree to an encrypted session, it falls back as it
  should. Everywhere resvg 0.50 (the drawings), zbus 6.5 (between Crake and its service), toml
  1.2.3, sha2 0.11.3, hickory-proto 0.26.4 (DNS), clap 4.6.10, notify-rust 4.19, ksni 0.3.8 (the
  tray icon on Linux) and anyhow 1.0.105: fixes and small additions, nothing you'd notice.

## 0.18.2 (2026-11-10)

### Underneath

- **The libraries Crake is built on are up to date.** GPUI, which draws Crake's windows, through
  gpui-kit 0.9 (on Linux it now follows the system's power mode); zbus 6.2.1 (between Crake and
  its service), toml 1.2.1, jiff 0.2.39 and resvg 0.49 (the drawings): fixes and small additions,
  nothing you'd notice. async-executor 1.14.1 replaces a release its authors withdrew.

## 0.18.1 (2026-11-04)

### Better

- **A question Crake asks waits for you.** When a tunnel's DNS knows a short name you typed
  (`expert`), Crake asks which tunnel's you mean, and until you choose the name doesn't open. That
  question was one line in What Crake did, where three newer lines pushed it out of sight, and
  nothing else said Crake was waiting. Now it's a notice at the top of the panel, with Use ACME's
  for each tunnel that knows the name and Not now, and the bird in the menu bar wears the amber
  triangle. The notice and the triangle go once you choose, say Not now, or after an hour. The
  Full log's row keeps its Use buttons for the rest of the day.

### Fixed

- **A short name is offered only from a tunnel that really knows it.** Some company DNS answers
  every name under one of its domains (with its GitLab's address, say), so that tunnel seemed to
  know every short name typed, and Crake asked which tunnel's `expert` you meant even when only
  one had it. Crake now checks with a made-up name under the same domain first, and leaves such
  an answer out.

## 0.18.0 (2026-11-04)

### New

- **Short names work through a tunnel.** Typed on its own, a name like https://expert/ only
  worked with a VPN client that completes every short name with the company's domain. When a
  tunnel's DNS knows one, Crake now asks which tunnel's you mean ("ACME knows expert as
  expert.corp.acme.internal.", Use ACME's), and from then on the short name works, through that
  tunnel. Only names you chose are completed, never `wpad`, and tunnel detail lists them under
  Short names, where Forget takes one back. "Ask every tunnel when a name is unknown" turns it
  off, as it does the rest.

### Fixed

- **An OpenVPN tunnel that loses its gateway says so.** When openvpn started over on its own
  (after the computer slept, say), the panel kept saying Connected while nothing went through,
  and at most that the tunnel's DNS didn't answer. Now it says "Lost the gateway · trying
  again…", and the log says "Initech is back." when it is, instead of "Initech is up." after
  every restart.
- **A sign-in that runs out in the night ends the tunnel, and says so.** When an OpenVPN gateway
  turned down the sign-in it had given hours before, Crake could leave the tunnel waiting for an
  answer nobody was asked for, still showing Connected. Now, when signing in again would need
  you (a page in the browser, a code), the tunnel stops with "Session expired", as an AnyConnect
  one does: switch it on to sign in again. Where the profile's own password is enough, it signs
  in again by itself.
- **OpenVPN waits between tries again.** While the network was gone, openvpn tried to reach its
  gateway hundreds of times a second; it now pauses between tries, as it does on its own.

## 0.17.0 (2026-10-29)

### New

- **Crake's first route says what just happened.** The first time Crake sends a host through a
  tunnel, the panel says so under it: only that host goes through, everything else still goes
  direct, and Undo puts it back. Got it, and it isn't said again.
- **Show in ACME, from the log.** Point at a routed row in the log (or reach it with Tab) and its
  tunnel's badge becomes "Show in ACME": tunnel detail opens on that host, its row lit.
- **A question about a route stays in the panel.** With "When two tunnels answer: Ask me", the
  notification about a host another tunnel answered for too went away on its own. Now the route
  in the panel keeps the question, "Nordbank answers for it too.", with Use Nordbank and Keep
  ACME, until you choose.

- **When a gateway doesn't answer, sign-in checks why.** It tries the internet, the gateway's
  name and its port, one at a time, and says where it stopped: "Internet is up", "Name found",
  "No answer on port 443". It says which of your other tunnels are still connected, and Copy for
  helpdesk includes what it found.

### Better

- **Routed hosts show on GNOME.** With "Quiet notification", GNOME put Crake's notification only
  in the list under the clock, so nothing showed on screen. It now shows briefly, as GNOME shows
  any app's.
- **A tunnel that lost its gateway says so.** While openconnect reaches its gateway again, the
  panel says "Lost the gateway · trying again…" instead of "Connecting…", and the log says which
  hosts can't be reached until it's back, then how long it was gone.
- **Tunnel detail says how long hosts are kept.** Each tab has one line on it: how long Crake
  keeps a learned host unused, that pinned hosts stay until you forget them, or that the gateway
  sent these when it connected. An empty Learned tab says nothing was learned through it yet.
- **Your own tunnels say how they learn.** In the panel, "Your profile" goes on with the mode you
  chose for it, as IT's tunnels say theirs.
- **The menu's first line says more.** "Listening · ACME, Nordbank · last route 13:21": which
  tunnels are on and when Crake last sent a host through one today.
- **Copy for helpdesk explains itself.** It starts with what Crake does in one sentence, and says
  how each tunnel is connected: since when, to which gateway, with which engine and on which
  address (gateway and address left out when you hide host names).
- **Settings' Names says what an address means.** Its help adds that Crake routes addresses, so
  another name on the same address goes through too.

- **The bird dims with its neighbours on a Mac.** On a display you're not using, macOS dims the
  menu bar's icons, and Crake's bird stayed bright among them. Now macOS draws it like its own
  icons; while it shows a badge or the call, it keeps its colours.

### Changed

- **Sign-in's finished steps wear a plain check.** Teal is for what Crake decided; a step done is
  just done.

### Fixed

- **A public site sent through a tunnel by mistake goes direct again within the hour.** On a
  network losing packets, one connection to a public site could get no answer directly while a
  company's tunnel answered, and Crake sent the site through that tunnel. It checked such sites
  again only when Crake was updated, so one could stay in the tunnel for days. Now every hour,
  while the tunnel is on, Crake tries each of them directly, on the port it was used on: one that
  answers goes direct again, and the log says so. A company's host that answers only from inside
  stays.
- **Traffic no longer says a site goes through a tunnel that's off.** "Where things go" listed what
  a tunnel had learned as going through it even while it was off. Those rows are greyed now and
  say the tunnel is off and the host goes direct for now.
- **Crake's service keeps its log on a Mac.** What it did and what openconnect told it (what a
  helpdesk asks for) went nowhere: `/var/log/craked.log` stayed empty. It's now in
  `/var/db/crake/craked.log`, readable by root alone like the rest of what the service keeps, and
  it starts again once it passes 8 MB (on Windows too, where it only grew). Linux's journal also
  loses the colour codes it had around every line.
- **A sign-in that ran out opens again by itself.** Switched off for a while, a tunnel keeps its
  sign-in so switching it on needs none, but the gateway forgets an unused one: switched on the
  next morning, the panel said "Ended by the gateway" and it took a second switch-on to sign in.
  Now the sign-in opens straight away; a tunnel that comes back on by itself says "Sign in again"
  and offers it.

## 0.16.0 (2026-10-27)

### Better

- **"Trust it" is remembered.** A gateway whose certificate no authority vouches for asked at every
  sign-in. Now it asks once; it asks again only if the gateway shows another certificate, and then
  says when you trusted the one before.
- **Tunnels stay connected through a Homebrew upgrade on a Mac.** `brew upgrade` stopped Crake's
  service the way an uninstall does, signing every tunnel out; now they come back signed in, as on
  Linux. Homebrew runs the installed version's steps, so this starts with the upgrade after this
  one.
- **Windows open between your bars.** Crake's windows are sized and centred in the room your
  system leaves beside its bars (GNOME's top bar and a bottom dock, the menu bar and Dock on a
  Mac, the taskbar), not a guess at it, so a tall window no longer runs under a dock.
- **A tunnel with hundreds of hosts scrolls smoothly.** Its window drew every host on every
  frame (over 20 ms each with 500 hosts); now only those in view, under 2 ms however many.
- **The bird is crisp on a Mac display that isn't Retina.** The menu bar halved the drawing made
  for Retina, and the bird's eye came out a grey smudge. It now has a drawing for those pixels too.
  The warning's triangle also ends cleanly in every tray, without a faint line under it.

### Fixed

- **Crake stays out of the Dock on a Mac.** It's a menu bar app, yet it sat in the Dock all the
  time. Now it shows there only while one of its windows is open, such as Settings or the log.
- **Crake trusts what your Mac trusts.** A gateway whose certificate your company's own authority
  signed asked "Crake can't vouch for…" at every sign-in on a Mac, even with that authority trusted
  in Keychain Access. Crake now hands openconnect the certificates you trust in the Keychain, as it
  reads the system's own on Linux.
- **The sign-in window is as tall as its card.** Since 0.15.4 it stood an empty band taller than
  the card, and before that the card could scroll though everything showed.
- **The bird matches your Mac's menu bar.** On macOS Tahoe the menu bar takes its colour from the
  wallpaper, and the bird was white or dark from dark mode alone, so it could sit dark on a dark bar.
  It now follows the menu bar itself.
- **Traffic and a profile open at their own height.** On a big screen they opened as tall as the
  screen allowed, most of it empty.

### Underneath

- **Crake talks to its service with zbus 6.** The library that carries everything between Crake
  and its service (and, on Linux, to the system's name lookup and OpenVPN 3) is a major version
  newer. Nothing you'd notice; it keeps Crake on the version that gets fixes.

## 0.15.4 (2026-10-26)

### Better

- **Copy a host from Traffic's picture.** Click a name on the right of the picture to copy it,
  as in the tables below it.
- **See the password you're typing.** The eye in sign-in's password field shows it, and hides it
  again.
- **The panel says why Crake's service isn't running on Windows.** When Windows wouldn't start it,
  most often because an antivirus refused it, the panel only said it wasn't running. Now it says
  what happened and what to do.

### Fixed

- **A certificate password that's wrong says so.** Crake asked for it again in the same words,
  so it looked as if nothing had happened. Now it says "That password didn't open it."
- **A company site that asks you to sign in from outside opens as it does in the office.** When
  the company's DNS gives a name another public address, one that only answers through the
  tunnel, Crake now uses that one. It used only private ones, so the site's public face asked
  for a username and password instead.
- **New tunnel waits for Crake's service.** Without it, the window closed as if the tunnel had
  been added, and nothing came. Now it stays open, says why, and adds the tunnel once you try
  again.
- **Internal names stay private when Linux forgets them.** If the system's name lookup
  dropped the names Crake keeps private while a tunnel is off, they went to public DNS
  until something else changed. Crake now looks every few seconds and puts them back.

- **No more "Crake quit unexpectedly" when upgrading on a Mac.** The Crake being replaced asked
  macOS about its service after its files were gone, and macOS crashed it.
- **The sign-in window shows all of itself on a Mac.** It could open shorter than its card and
  stop growing, so Cancel was cut in half and the card scrolled.
- **Window titles are level with the Mac's window buttons.** Traffic's and the profile editor's
  titles stood a few points above them.
- **Crake's windows look like Windows' own on Windows 11.** They were square with a light
  fringe at the corners; now Windows rounds them and draws their edge, as it does the panel.

## 0.15.3 (2026-10-26)

### Fixed

- **Crake's service starts again after `brew upgrade` on a Mac.** Homebrew stops it while
  upgrading, and macOS didn't start it again: the panel said "Crake's service isn't running."
  until the Mac was restarted or Crake was switched off and on in System Settings. Now Crake
  starts it again itself. If macOS asks for your OK once more, the panel takes you there. Your
  tunnels still switch off during the upgrade.
- **A network that blocks UDP is remembered on a Mac and on Windows too.** Crake noticed it and
  carried on over TCP, but forgot the network, so each start there waited again for the UDP
  channel to fail. Now the next start goes over TCP at once, as on Linux.
- **No more "Where is use_default?" on a Mac.** The first notification made macOS ask which
  app "use_default" is. Notifications now come from Crake itself.
- **⌘W closes a window and ⌘Q quits Crake on a Mac.** Neither did anything. ⌘Q quits the app;
  your tunnels stay up, as with Quit in the menu.
- **The sign-in window fits on a second screen on a Mac.** On a screen taller than the Mac's
  own, its card was cut short and scrolled, Cancel half hidden.
- **Window titles keep clear of the Mac's window buttons.** Traffic's title touched the green
  button.

### Underneath

- **The libraries Crake is built on are up to date.** tokio 1.54.1, libc 0.2.191, sha2 0.11.1,
  ksni 0.3.7 (the tray icon on Linux) and syn 3.0.9: fixes and small additions, nothing you'd
  notice.

## 0.15.2 (2026-10-26)

### Fixed

- **Websites open without a pause on a Mac or Windows PC.** While a tunnel was up, every new
  website name could take three seconds when the network's first DNS server doesn't answer and
  its second does: Crake asked the silent one first every time and waited it out. Now it asks
  the one that answered last first, and the next one too after a moment's quiet.

## 0.15.1 (2026-10-25)

### Better

- **On a Mac, the bird in the menu bar is the size of its neighbours.** It was the largest icon
  there, a little soft and sitting low: drawn for Linux's small bars and stretched. Now it's drawn
  for the Mac's own bar, as tall as the icons beside it and on their line, with a rounder eye, and
  asleep it's dimmed less, so it doesn't look disabled.

### Fixed

- **The call marks read on a light bar.** When Crake routes a host, the two marks in front of the
  bird's bill were the dark theme's teal, faint on Windows' light taskbar or a light Mac menu bar.
  They're the light theme's teal there now.

## 0.15.0 (2026-10-25)

### New

- **What's new, after an update.** The first time you open the panel after Crake is updated, it
  says so, with how many changes there are since the version you had, and What's new shows them
  in these words. Settings → About has it too, for any time.

### Better

- **What scrolls says so.** The log, Settings, tunnel detail, Traffic, New tunnel and its lists,
  the sign-in window, What's new and the panel show a scrollbar while you point at them, when
  there's more than fits. It fades away when you move on.
- **Switched off and on, an OpenVPN tunnel doesn't send you to the browser again.** After you sign
  in in the browser, Crake keeps the gateway's sign-in, as it does AnyConnect's, until it runs out
  or the computer restarts. It has done so since 0.11; this is the first time it's said.
- **"Crake X is out" downloads the installer itself on Windows and Mac.** Its Download button
  opened the release's page, with a file for every system; it now fetches the one for your computer
  (the ARM installer on Windows on ARM).

### Fixed

- **Your log is yours alone.** Crake's log (which hosts you reached, and when), the hosts it learned
  and its traffic counts could be read by every user of the computer, from its files and from
  Crake's service, and its decisions were announced to all of them. Now the files are readable by
  Crake's service alone, it answers only the person at the computer, and tells only them. Settings
  said the log was in your home folder; it says where it really is now.
- **An OpenVPN tunnel switched on again, or kept through an update, asks for your sign-in less
  often.** The gateway can turn the kept sign-in away by mistake when the new connection happens
  to come from the same port as one that just ended. Crake tries once more before asking you.
- **A company site with a public and a private address stays inside, over IPv6 too.** When your
  company's DNS gives a public name a private address, Crake sends it through the tunnel; the
  name's public IPv6 address was still handed out, and an app that tries IPv6 first went to the
  public site, which turns outsiders away. Now only the private address is given.
- **The first connection to a host Crake just learned is no longer cut off.** If the app tried
  again at the very moment Crake routed the host, that try could leave the tunnel with your
  network's own address; where the gateway could answer that address (on the office network), the
  page started loading and was then reset. Nothing leaves a tunnel with another address now, so
  the app's next try goes through.
- **Installing with Homebrew no longer prints a warning.** "Calling string comparison format for
  `depends_on macos:` is deprecated" came from Crake's cask, not from your Mac.
- **Opening an IPsec certificate file is safer.** ctutils, which Crake uses when it opens a
  `.p12` certificate with its password, is updated to 0.4.5: before, its comparisons could take
  slightly different times depending on the secret (RUSTSEC-2026-0385). It all happens on your
  own computer, so the risk was small.

## 0.14.0 (2026-10-21)

### New

- **IPsec gateways that prove themselves with a certificate.** New tunnel asks how the gateway
  proves itself: with a key from your IT team, or with its certificate, as a website does. Crake
  checks that the certificate is for the gateway, signed by an authority this computer knows or by
  the one your IT team gave. When no authority here vouches for it, Crake shows you whose it is and
  who signed it, and asks before trusting it, as it does for AnyConnect gateways. If it changes
  later, Crake asks again and says so. A certificate made out to another name is never offered to
  be trusted.
- **Sign in to an IPsec gateway with your own certificate.** New tunnel's step 2 offers "Certificate"
  and "Certificate and password" beside "Username and password": choose the .p12, .pfx or .pem file
  your IT team gave you, and Crake keeps a copy in your keyring. Its password is asked as "Unlock your
  certificate", and remembered when you tick it. A certificate that has run out is said before
  anything is sent. A certificate the gateway turns down is said as the certificate, not the password.

### Fixed

- **"Remember the password in your keyring" for a certificate's file is kept.** Ticked when OpenVPN
  asked for a profile key's password, it was shown but forgotten.
- **No AnyConnect groups for an IPsec tunnel.** Choosing IPsec at a gateway that also answered as
  AnyConnect showed AnyConnect's sign-in groups, which IPsec doesn't use.
- **A failed sign-in names who said why.** When an IPsec or OpenVPN tunnel couldn't sign in, the
  sign-in window put strongSwan's or OpenVPN's words after "openconnect said:". It now names them.

## 0.13.1 (2026-10-21)

### Fixed

- **Every network an IPsec gateway offers shows in tunnel detail.** A gateway offering two networks
  showed only the first under "From the gateway", and only that one was raced on the first
  connection. Both are now.

## 0.13.0 (2026-10-20)

### New

- **IPsec on NixOS.** `services.crake.ipsec = true;` brings strongSwan and runs Crake's own charon
  for IPsec tunnels, as the other distributions' packages do. New tunnel says that line on NixOS
  instead of an apt command.

- **Crake for Windows on ARM (preview).** Windows on ARM can't load the drivers made for Intel and
  AMD processors, so it gets its own installer, `crake-setup-<version>-arm64.exe`, with openconnect,
  OpenVPN and their drivers built for ARM. Each installer tells you if you picked the other one.

- **Your IT team can set up IPsec tunnels.** A file in Crake's managed folder can now describe an
  IPsec (IKEv2) tunnel: the gateway, its identity, the pre-shared key in a file of its own (kept
  root's alone; a key anyone on the computer can read is refused), the company's domains and what
  may go through. You switch it on and sign in with your password, as with your own. craked.toml
  takes the same.

### Better

- **"Change the key…" when the gateway turns the key down.** An IPsec sign-in refused for its key
  now ends with a button that opens the tunnel's Edit, instead of Try again, which couldn't help.

### Fixed

- **A certificate check fixed in a library Crake carries.** rustls-webpki, part of the window
  toolkit's web client, could accept a certificate chain through intermediates that are no longer
  trusted (RUSTSEC-2026-0382); updated to 0.103.16. Crake itself doesn't fetch anything through it
  (its update check uses your system's curl), and your tunnels' TLS is openconnect's and OpenVPN's.

- **Signing in through the browser works for AnyConnect and other openconnect gateways.** Crake
  handed openconnect the browser's name without its folder, and openconnect doesn't look for it, so
  the browser never opened on Linux or macOS and the sign-in waited forever. It's found where your
  system keeps it now. (Found by a new test that plays a Cisco gateway's browser sign-in.)

- **IPsec tunnels come back after an update.** Updating Crake switched IPsec tunnels off. Now they
  switch on again by themselves, and if you keep the password in your keyring they sign in without
  asking.

- **Names kept private once another VPN client lets them go.** When another VPN program had been
  serving a company's names and stopped, Crake took them back to keep them private, but if the
  system's resolver wasn't ready that moment, it never tried again, and those names could go to
  the internet's DNS. It tries again two seconds later now.

## 0.12.0 (2026-10-20)

### New

- **IPsec (IKEv2) tunnels, on Linux (Beta).** New tunnel has an IPsec card for FortiGate's "IPsec
  VPN" and other IKEv2 gateways: the gateway, the key your IT team gave you and, if they named them,
  the company's domains; then your username. Crake runs strongSwan's charon itself and asks your
  password when you switch the tunnel on, keeping it in your keyring if you tick Remember. As
  always, only the hosts that need the tunnel go through it. Needs strongSwan (New tunnel says the
  command); Crake's runs beside a strongSwan of your own and leaves it alone. A wrong key is said as
  such: "The key doesn't match". On Fedora, a small SELinux module of Crake's lets strongSwan
  read Crake's settings.

- **You choose whether a password is kept.** Every password the sign-in window asks for has
  "Remember the password in your keyring", ticked to start with; before, a gateway's password was
  kept without a word, and only a certificate's had the box. One-time codes are never kept.

### Better

- **Updating Crake on Windows keeps your tunnels signed in, from this version on.** Installing a
  newer Crake stopped its service the plain way, which signed every tunnel out; you had to sign in
  again. From now on the old service hands the tunnels to the new one, as the Linux and macOS
  packages do: they come back on their own, with what they had learned. The update to this
  version still signs you out once, since it's the older service that stops.

- **Crake's DNS rules come back on Windows and macOS.** If another program removed the rule that
  sends a company's names to its tunnel (Windows' name resolution policy, or macOS' /etc/resolver
  file), those names went to the network's DNS until the tunnel reconnected. Crake now notices
  within moments and puts its rule back, as it already did on Linux.

- **Browser sign-in on Windows says why it isn't there.** The openconnect Crake brings on Windows
  can't sign in through the browser. New tunnel said it "needs openconnect 9 or newer; this computer
  has 9.12", and a tunnel set to it failed with openconnect's own words. Both now say it isn't built
  into the openconnect Crake uses there, and to use a username and password or a certificate.

- **Crake's notifications carry the bird.** They name Crake's icon and its desktop entry, so the
  desktop shows them with Crake's icon and files them under Crake, as other apps' are.

- **The seconds count where you'd expect.** "Asking the gateway…" and "Saving the report…" stay
  quiet for two seconds, then count from 3 s, the second you're in, not a 2 you've just sat through.
  The bird beside "Asking the gateway…" is drawn in the text's colour now: teal is kept for what
  Crake decided.

### Changed

- **Teal means one thing again.** Small actions and links (Import .ovpn…, Edit…, Copy for helpdesk,
  About's links) are ink and underlined, as Diagnostics' Open already was; the update notice's
  Restart and Download are buttons, as other notices' are. Teal is left to what Crake decided, what's
  chosen or on, and the one main button. Copy for helpdesk now says "Copied".

### Fixed

- **Your IT team's tunnels on Windows and macOS.** Tunnels your IT team puts in Crake's managed
  folder (ProgramData\Crake\managed.d on Windows) were read only when a craked.toml was there too,
  which Windows' and macOS' installers don't make, so they never showed up. They do now.

- **Names only your company knows work on Windows with IPv6 about.** When a company's DNS
  answered a name's IPv4 address but refused its IPv6 one, Crake passed on the internet's "no such
  name" for the IPv6 question, and Windows then forgot the IPv4 answer too, so the name didn't
  resolve. Crake now says the name exists without an IPv6 address.

- **Moving a tunnel to TCP is tried twice.** On a network that blocks UDP, Crake moves the tunnel
  over to TCP on the same sign-in. If the gateway wasn't done with the old connection yet, the move
  failed and the tunnel said it stopped unexpectedly. Crake now tries it once more, a moment later.

- **A host another tunnel learned can go through this one.** Once a tunnel had learned a host, no
  other tunnel could learn it, even with that tunnel switched off (or gone, when your IT team removed
  theirs), so the host went nowhere. Now only a tunnel that's up keeps a host to itself, and switching
  one off lets the others reach what it carried straight away.

- **A tunnel whose DNS stops answering hands over cleanly.** When a company's DNS goes quiet, Crake
  answers the names it has seen with their last address. For a moment at the switch, a name asked
  could go to the internet's DNS instead (against "Keep internal names private"), or wait on an
  answerer that wasn't listening yet. Crake's answerer is now listening before it takes the names
  over. And if Crake's service ended during such an outage (a crash, a reboot), the company's names
  kept failing once it was back, until the next outage; now they work again as soon as it starts.

- **On a network that blocks UDP, a tunnel isn't called connected too soon.** When AnyConnect's UDP
  channel can't get through, Crake moves the tunnel over to TCP on the same sign-in. For about three
  seconds of that, the panel said Connected while the tunnel was still being moved, and internal
  names looked up then failed. It now says Connecting until the tunnel over TCP is up, and the log
  says the tunnel is up rather than "back".

- **Everything stays on a small screen.** On a 1366×768 laptop, Settings ran off the bottom of the
  screen, the panel's footer went missing once there were four tunnels, and a gateway's long list
  of groups pushed Cancel out of the sign-in window. Each now fits its screen and scrolls what
  doesn't fit, with its buttons kept in view; New tunnel's dropdowns scroll too.

### Underneath

- **Windows drawn with the newest GPUI.** The toolkit Crake draws its windows with is updated
  (0.7.3), with Crake's own fix for placing the panel at the tray carried over. It needs about
  thirty fewer libraries than before.

## 0.11.1 (2026-10-19)

### Better

- **OpenVPN is no longer Beta.** Crake's own OpenVPN has signed in to a real company gateway
  through the browser and reached its internal network, so New tunnel shows it beside AnyConnect,
  without the Beta tag.

- **"Saved …" goes when you move on.** The line under "Save a report…" stays while you're in
  Diagnostics, to open the file or show it in its folder, and goes when you choose another section;
  a save still under way waits for you to see how it went. It also says when names and addresses
  were left out. Close Settings while a report is saving and a notification says how it went.

### Fixed

- **"Hide names and addresses when sharing" hides them all.** A report could still name a host
  whose company domain ends in a digit, or one written with its port, after "host=", in a list, in a
  range of addresses, as a Mac shortens a network, or as one word where your DNS settings list
  domains; and OpenVPN's gateway address in Crake's service log. Now they're "a host" too, and your
  tunnels' names stay, so a report still says whose each line is. Whatever the setting, e-mail
  addresses, more sign-in cookies and file paths wherever they stand (a Windows path with a space
  in it gave away a surname) are left out.

### Underneath

- **The libraries Crake is built on are up to date.** tokio 1.53.3 marked the way Crake's service
  watched its own kernel connections as unsafe; it now uses tokio's safe replacement. Also
  serde_json 1.0.154, base64 0.23, resvg 0.48 and, on a Mac, system-configuration 0.8, with which a
  busy Mac refusing Crake a look at its network settings is asked again rather than caught as a
  crash.

## 0.11.0 (2026-10-19)

### New

- **Crake runs OpenVPN profiles itself.** Import the .ovpn file your IT team gave you (New
  tunnel, beside Gateway): Crake picks OpenVPN, takes the gateway and a name from the file, and
  keeps its own copy, which only its service can read. Signing in through your browser, with a
  password, a code or a certificate's password works as the profile says. A profile that would run
  something on your computer is refused, saying why. Beta until it has met a real gateway. The
  packages now recommend openvpn.

- **IT can set up OpenVPN tunnels too.** A managed profile in `/etc/crake/managed.d` can name a
  `.ovpn` file beside it (`protocol = "openvpn"`, `profile = "initech.ovpn"`), with the same
  learning policy as AnyConnect's; Crake checks the file as it does one you import, and says why
  if it can't run it.

- **OpenVPN on Windows and macOS too.** On Windows it comes with Crake, with its drivers; on a Mac
  it comes with Homebrew's cask (`brew install openvpn` otherwise). On Windows, too, a company's
  internal names go to its DNS and are routed before the first packet.

- **A report for whoever is helping you.** When something isn't working, Settings → Diagnostics →
  "Save a report…" saves one text file with what they need to see: how this computer connects to
  networks and what Crake added, whether the internet and each tunnel's names answer right then,
  the last day of Crake's decisions and its service's own log. Passwords, sign-ins, keys, profiles
  and your devices' hardware addresses are never in it; with "Hide names and addresses when
  sharing" on (Settings → Privacy & log; it was "Hide host names in helpdesk copies"), the places
  you connected to are left out too. Crake sends it nowhere: Open it, read it, then send it
  yourself. From a terminal, `crake report` saves the same file. The log's Export, which saved its
  rows as a file, is gone: Copy for helpdesk still copies them.

### Better

- **The tray's badge reads now.** When a tunnel stops or Crake needs you, the badge sits at the
  bird's bottom right, larger, with a "!" drawn on whole pixels, so it reads at a bar's small size.
  On a light taskbar or menu bar it's a deeper red or amber, so it stands out there too.

- **OpenVPN remembers your sign-in.** After a username and password that worked, Crake keeps them
  in your keyring, as it does for AnyConnect, and doesn't ask again. If the gateway refuses them,
  Crake forgets them and asks.

- **Public sites a tunnel took by mistake go direct again on Windows and macOS too.** Once per
  version, Crake tries each public address a tunnel learned and forgets those that answer
  directly, as it already did on Linux.

### Changed

- **Your OpenVPN 3 tunnels move to it.** Each one is copied over once, while it's off, and the log
  says so; OpenVPN 3 keeps its own profile. One whose profile OpenVPN 3 keeps locked stays where it
  is, and the panel asks for its .ovpn file.

### Fixed

- **On Windows, what Crake keeps is yours alone.** Its log and the hosts it learned for each tunnel
  were readable by every user of the PC; now only Windows itself and administrators can read them.

- **Another VPN client's names keep working on Windows.** With "Keep internal names private" on,
  Crake no longer holds back names that another VPN client on the PC serves (AnyConnect,
  GlobalProtect and the like), as it already didn't on Linux and macOS.

- **An internal site right after connecting works on networks that block UDP.** When a tunnel
  restarted over TCP in its first seconds, a site opened in that moment could be left direct for ten
  minutes ("No answer just then"); Crake now tries it again on the next attempt. The same when a
  tunnel comes up after a site found no answer: it's tried through it at once.

- **On a Mac, switching a tunnel off undoes all of it.** Crake turns on the Mac's packet filter
  while a tunnel is up, for connections that started before a host was routed. Switching the
  tunnel off, or quitting Crake, could leave the filter on, with Crake's rule for that tunnel
  still in it. Now both go. If Crake's service ever stops without tidying up, it does so the next
  time it starts.

## 0.10.4 (2026-10-17)

### Fixed

- **No more large pointer for a moment.** Coming onto a Crake window, the pointer could blink
  large for an instant: GNOME had given XWayland's background a pointer at an older scale's size,
  which shows before the window's own. Crake now gives it your theme's pointer at today's size,
  and keeps it so when the scale or the pointer size changes.

## 0.10.3 (2026-10-17)

### Fixed

- **The panel stays above the bar.** With long names in "What Crake did" (an Azure cluster's
  private-link name, say), the panel opened from a bottom bar could grow down under it, hiding the
  last tunnel and the buttons. It grows upward again, and long names break after a dot instead of
  in the middle of a word, in the panel and the log.

- **The pointer is its right size from the start.** Over Crake's windows the arrow could be too
  big until the pointer had been over a button once. Each window now has its own arrow from the
  moment it opens.

## 0.10.2 (2026-10-17)

### Fixed

- **"Keep internal names private" says when it can't.** If another DNS server on your computer
  holds the port Crake answers on, or Crake can't add its private DNS link, Settings → Names now
  says so under the setting, and Crake keeps trying. Before, it failed quietly, and with such a
  server running the names could reach it and go out to your provider's DNS.

## 0.10.1 (2026-10-17)

### Changed

- **The app icon is the bird in one ink.** The corncrake's colours are gone from the icon: it's
  the same light bird as in the panel and the bar, calling in teal, on the dark tile.

### Fixed

- **The pointer keeps its size.** After the display's scale changed while Crake ran (a laptop
  docked to a large monitor, or undocked), pointing at a button or a field in Crake's windows
  showed a pointer twice (or half) its size. It follows the scale now, and the cursor size set in
  Accessibility too.

- **Traffic's tick stays on a host you pinned.** A host Crake sent through a tunnel lost its
  two-stroke tick in Traffic once you pinned it; it keeps it now. Hosts you added yourself have none.

- **Traffic's ticks have room.** The line to a destination Crake learned stopped under its
  two-stroke tick, and packets ran beneath it; it now ends before the tick.

- **The bird in the bar is smooth again at its smallest.** 0.10.0 drew it pixel by pixel at 16 px,
  and next to the bar's other icons it looked pixelated; it's drawn with soft edges, as at every
  other size, with the cut of its wing back.

## 0.10.0 (2026-10-17)

### New

- **Crake says so when your desktop shows no tray icons.** Stock GNOME on Fedora and Debian
  shows none without its AppIndicator extension, and Crake used to start with nothing on screen.
  Now its panel opens with a note when you start it, and at login it sends one notification. Where
  it can, Crake switches the extension on in one click, or gives you the command to install it.
  Settings' bird row says the same.

### Better

- **Sign-in asks in words.** "ACME asks for your group", "…for a code", "…for your username",
  with the gateway's own words quoted under it, instead of "ACME asks: GROUP". A field Crake
  doesn't know keeps the gateway's word.

- **Small things in the panel and New tunnel.** A notice's "Got it" is the same bordered button
  everywhere; the dot next to "Trouble" is red, as the bird's badge is; "Found a Cisco AnyConnect
  gateway" wears a plain check (the two-stroke tick is for hosts Crake routed); the note under
  "Stay signed in" about your browser is gone (the sign-in card says it); a number and its unit
  ("38 ms") no longer part at a line's end; the Traffic window's margins match the other windows'.
  The amber of "needs you" is a touch deeper in the light theme, so it reads against the panel.

- **Tunnel detail reads as its screen.** Pin and Forget are quiet bordered buttons again (they had
  become bare bold words), "last used" lines up on the right, a pinned host shows nothing there
  (its line says it's kept), and the title row says "Switch off", the words used everywhere else.

- **The log's empty day says it once.** "Nothing to tell today. No host needed a decision." under
  the day's chart, instead of a summary of zeros and "Nothing matches today"; a host left alone has
  no badge any more; the "Scroll to zoom · drag to move" hint shows only while you point at the
  chart.

- **Settings is quieter.** "Remove…" and "Clear log…" are plain buttons until you point at them
  (red is for something that stopped, or for the question "Remove ACME?" itself); the "?" marks
  stay only where their card says more than the line under the setting; the row that only means
  something when Crake starts at login is dimmed less, so it can still be read; and Privacy's
  statement sits on a plain surface.

### Changed

- **Traffic shows its decisions, not its tunnels, in teal.** The packets moving through the graph
  are grey on every way now; the two-stroke tick marks each destination Crake learned, in the
  graph and in the table's "Way" column (it was "Goes"), the same tick as under the chart. Long
  names aren't cut short any more.

- **A new bird.** The one in the bar was a plain head; now it's a crake with its head raised,
  calling: a short bill parted at the tip, a square eye, the folded wing one cut across the
  breast. It opens its bill when it calls (a host sent through a tunnel), and drops its head to
  sleep. The same bird is in the panel, in Settings and on the app icon, where it wears the
  corncrake's own colours.

### Fixed

- **Settings no longer says the bird is in the "top bar".** It's "the tray" on Linux and Windows
  and "the menu bar" on a Mac, with the bird itself next to the words, drawn the way that bar shows
  it. Its "?" now says what each look of the bird means: asleep, dashed, awake, two teal marks, an
  amber triangle, a red badge.

## 0.9.0 (2026-10-16)

- **A host that didn't answer once is no longer called "probably down".** The log now says what
  happened: "No answer just then, directly or through ACME. Nothing was changed."

- **Crake can be used from the keyboard.** Tab and Shift+Tab move through the panel, tunnel detail,
  Settings, the log, Traffic and the editor; Enter or Space presses what's in focus, and a ring
  shows where you are.

- **Public sites an older Crake sent through a company by mistake go direct again.** Before 0.8.0,
  one lost connection on a shaky network could send a public site through a tunnel for good (it's
  kept while it's used). Once after an update, Crake tries each such site directly and forgets the
  ones that answer, and says so in the log. Linux for now.

- **Switching an OpenVPN 3 tunnel off no longer says it "stopped unexpectedly".** Crake ended the
  session before telling its service, which sometimes noticed the tunnel's device gone first and
  called it ended by OpenVPN 3. The service is told first now, and a device missing for a moment
  isn't taken for a stop.

- **An edited OpenVPN 3 profile is never thrown away by one key.** With changes not saved, Escape,
  the × or Cancel ask first ("Leave without saving?"), and Keep editing is the default.
- **New tunnel gets out of the way once the gateway has answered.** The protocol list folds into
  "Choose the protocol yourself", so the next field is in view; opened, the protocols sit under
  "Used with real gateways" and "Beta" instead of a badge on each.
- **Traffic's numbers agree with their order.** The busiest places and connections show the rate
  they're ordered by (the last twenty seconds or so), so a row never shows more than the one above.
- **Traffic keeps teal for Crake's decisions.** The last five minutes are drawn in greys, with a
  teal tick where Crake sent a host through a tunnel; every way out has the same grey outline.
- **Quieter hosts in tunnel detail.** Pin and Forget no longer look like a wall of buttons; they fill
  in when pointed at, and a pinned host counts once, under Pinned.
- **The panel's bird says what the bird in the bar says**, with its amber triangle or red badge, and
  the leftover OpenVPN 3 notice has a Copy button inside the command, a Got it button, and says it
  goes away by itself.

- **A process OpenVPN 3 left running is shown in the panel, with the command that stops it.** The
  notice is tinted amber and has Copy and Got it beside the command; it goes by itself once the
  process has ended. The bird in the bar wears a small amber triangle meanwhile (a red badge, for a
  tunnel that stopped, takes its place). Crake doesn't end another program's process itself.

## 0.8.3 (2026-10-15)

- **Traffic names things better and stays still when nothing flows.** Many names can share one
  address (a company's DNS often gives every name under a domain the same one); a connection now
  keeps the name it was first seen with instead of the latest one looked up. A tunnel carrying only
  its keepalives no longer shows packets moving while it says 0 KB/s.

## 0.8.2 (2026-10-15)

- **"Crake was updated" now appears after a package update.** The app kept running against the new
  service without noticing it had changed, so the panel never said to restart. Now it notices within
  a couple of seconds and offers Restart.
- **Firefox no longer hangs when another OpenVPN 3 session reconnects.** OpenVPN 3 sends every name
  to a tunnel's company for a moment whenever any of its sessions reconnects; Crake used to put
  things back within two seconds, long enough for Firefox's proxy auto-detect to ask in that moment
  and hang. Now it's put back at once.
- **Crake tells you when OpenVPN 3 leaves a connection running.** OpenVPN 3 can lose track of a
  session's process: the session ends, the process doesn't, and it keeps reconnecting on its own
  for days, changing your other tunnels' DNS each time. When Crake sees that happen to one of your
  sessions, it says so in the log and a notification, with the command that stops it.
- **Crake no longer leaves an OpenVPN 3 session it can't follow.** A session Crake started is ended
  if anything goes wrong before it's connected, and Crake doesn't tell a session to connect when
  something else already has (two at once were how OpenVPN 3 lost those processes).
- **Traffic is calmer.** The rates follow the traffic over a few seconds instead of jumping every
  second, the busiest places and the connections keep their places unless the traffic really
  shifts, and packets are drawn above every path instead of disappearing under the one crossing it.

## 0.8.1 (2026-10-15)

- **OpenVPN 3 tunnels work again.** 0.8.0 lost an OpenVPN 3 tunnel's routing a second after it came
  up and left it "connecting": a sign-in through the browser looked stuck. Fixed: while the
  session's device is there, the tunnel stays up, and a session that reconnects is handed over
  again.
- **An update keeps an OpenVPN 3 tunnel's names.** After an update, an OpenVPN 3 tunnel could come
  back with none of its domains, and OpenVPN 3 could then send every name on the computer to the
  company's DNS (Firefox hung looking for a proxy). The tunnel's DNS and domains now go along with
  the handover.

## 0.8.0 (2026-10-15)

- **Traffic, live.** A new window, from the panel's Traffic button, shows what goes where right
  now: this computer, each tunnel that's up and direct, the busiest places each one reaches, and
  packets ticking along every path as they go. Under it, the last five minutes, the connections
  open right now and every rule Crake has. On Windows only TCP connections are listed (Windows
  doesn't say where UDP goes); a connection's bytes count from when the window first looked. It's
  only asked for while the window is open, and stays on this computer like everything Crake sees.
- **Edit an OpenVPN 3 profile in Crake.** An OpenVPN 3 tunnel's details have "Edit…" next to its
  profile: its text opens in a window, certificates and keys folded away and kept as they are.
  "Save and reconnect" gives OpenVPN 3 the new text and reconnects the tunnel; if OpenVPN 3
  refuses it, it says why and nothing changes. For people who tune their own profiles.
- **"Is it safe?"** Settings → About answers it in four lines: nothing leaves your computer, what
  happens if Crake stops, what your company sees, and who can change what.
- **Hover.** A window's × turns red while you point at it, and Settings' sections light up softly
  under the pointer.
- **Whole names.** A long host name cut short with "…" in a tunnel's details or the Traffic window
  shows whole when you point at it, and a click copies it.
- **Dismiss a stopped tunnel.** A tunnel that stopped on its own has a Dismiss button next to why in
  the panel: it goes back to plain "Off" and the red badge leaves the bird. Why it stopped is still
  in its details and the log.
- **The bird says what's up.** With a tunnel stopped and nothing else connected, the bird sleeps,
  with the red badge; it no longer looks awake as if something were connected. While another tunnel
  connects, it's drawn dashed with the badge.
- **No company detours for public sites.** One connection to a public site that got no answer (a
  lost packet on Wi-Fi), or a minute when the network itself had trouble, could send that site
  through a company's tunnel for a week, and break it when that tunnel's session ended. Crake now
  tries a public site directly once more before sending it through a tunnel, and leaves public
  sites alone while several places stop answering at once.
- **OpenVPN 3 profiles found the first time.** Switching on an OpenVPN 3 tunnel sometimes said its
  profile wasn't there, and "Try again" worked: openvpn3 had only just started. Crake now gives it
  a moment.
- **OpenVPN 3 tunnels survive a reconnect.** When openvpn3 sets a session up again (the network
  dropped for a moment, the computer woke up), Crake says the tunnel is reconnecting and routes
  through it again once it's back. It used to call the tunnel stopped while the session carried on.

## 0.7.0 (2026-10-14)

- **Crake says when it was updated and needs a restart:** after a package update the panel says
  "Crake was updated to X. Restart it to finish.", and Restart does it with your tunnels kept up.
- **Crake tells you when a new version is out,** where nothing else updates it (a Mac without
  Homebrew, Windows, a .deb or .rpm installed from a file): once a day it asks dorhawk.software for
  the newest version's number and the panel links its download page. Settings → General switches
  it off.
- **The panel no longer blinks and jumps when it changes size,** e.g. after Undo or Redo with a
  bar at the bottom of the screen: it grows and shrinks in place instead of opening again.

- **The sign-in window goes behind other windows** when you click elsewhere, like any window. It
  stayed above everything, even over the browser page of a web sign-in.

- **Forget all in a tunnel's detail.** One button empties what Crake learned for a tunnel, and
  what you sent direct with Undo, so it learns again from scratch as you use things. It asks first;
  pinned hosts stay.

- **On a Mac, System Settings lists Crake by its name.** Its service and "Start when you log in"
  are now registered by Crake itself, so Login Items & Extensions shows them as Crake, not under
  the name on its developer certificate. macOS asks you to switch the service on once: Crake opens
  after installing, and its panel says so, with a button to the right page. Nothing is routed
  until then.

## 0.6.1 (2026-10-14)

- **Crake no longer gets in the way of another VPN client signed in to the same company.** With
  "Keep internal names private" on, Crake refused a company's names while its own tunnel was off,
  even when AnyConnect or openconnect was connected there: every internal name failed (seen on a
  Mac). Names another VPN client serves are now left to it, and kept private again once it
  disconnects. On a Mac, Crake's service also no longer stops when macOS briefly refuses it its
  network settings.

- **Crake keeps a tunnel's DNS to its own domains, even when another program changes it.**
  openvpn3, when one of its sessions reconnects, set another OpenVPN 3 tunnel's DNS back to its
  own: every lookup, public ones included, went to that company's DNS, and short names like
  "wpad" turned into the company's (a browser auto-detecting its proxy then hung). Crake now
  notices within seconds and puts its own settings back.
- **OpenVPN 3 profiles whose sessions don't name their device can be used.** For some profiles
  (seen with an Azure VPN gateway's) openvpn3 never says which device a session uses; Crake now
  finds it from the process running the session, where it said "didn't say which device the
  session uses". If Crake still can't take a session over, it ends it rather than leave it up
  unrouted.

## 0.6.0 (2026-10-14)

- **Crake keeps its size when a monitor with another scale is plugged in.** On Linux, a laptop
  at 100% that got a HiDPI monitor showed Crake's windows at half size until Crake was started
  again, and the panel opened away from the tray icon. Crake now follows the desktop's scale as
  it changes, and the panel opens at the icon at any scale.
- **An OpenVPN 3 tunnel whose session ended behind Crake's back shows as down.** When openvpn3
  ended a session while Crake's window wasn't running (it does when the app that started it
  quits), the tunnel stayed "Connected · its DNS doesn't answer" for good. Crake now notices
  within seconds that the session's device is gone and says the tunnel stopped.
- **Signing in to OpenVPN 3 again no longer ends in "isn't a VPN device".** openvpn3 can say a
  session is connected a moment before it names its device; Crake now waits for the name instead
  of giving up and ending the session. If Crake can't use a session, the log says why.
- **A tunnel that stopped says why**, when Crake knows: "Session expired", "Ended by the gateway",
  "Sign-in refused" or "Ended by OpenVPN 3" instead of "Couldn't stay connected" in the panel,
  and the whole sentence in the tunnel's detail.
- **The tray shows that Crake is connecting while you sign in again** to a tunnel that stopped,
  instead of keeping its red "!" until the sign-in is done.

## 0.5.0 (2026-10-13)

- **The panel says when a browser looks names up itself.** Firefox with DNS over HTTPS on, or
  Chrome, Edge and Brave with Secure DNS set to a provider of their own, ask their own DNS, so
  Crake can't send a company's names through the tunnel before they connect: the first visit
  there waits a few seconds. A notice under the tunnel says so, and what fixes it, until "Got it".
- **"Copy for helpdesk" says what Crake sees on this computer:** each tunnel's device, address and
  DNS, who answers the computer's DNS, and which browsers look names up themselves (DNS over
  HTTPS, where Crake can't route a company's names before the first packet). A helpdesk no
  longer has to ask you to look it up (with host names hidden, the addresses are left out too).
- **"Start when you log in" set up by an older Crake is brought up to date** when Crake starts, so
  on macOS it too shows as Crake, with its icon, in System Settings' background items.
- **macOS and Windows: when the network's DNS stops answering, the internet keeps working.** While
  a tunnel is up, Crake answers the computer's DNS and asks the network's servers in its stead. If
  they stop answering (a hotel's sign-in page, a network that changed), Crake now gives the
  computer its own DNS back, says so, and tries again two minutes later.
- **Undo and Redo change the chart's tick, and only that.** Undo takes one off its count, or turns
  it grey when nothing's left; Redo puts it back. Undoing and redoing used to add a decision each
  time, as if Crake had routed the host again.

## 0.4.0 (2026-10-13)

- **macOS: a tunnel can no longer take the whole internet down.** While a tunnel is up, Crake
  answers the Mac's DNS so it can find names only a company knows. On a Mac whose DNS servers it
  couldn't read, every name failed; it now leaves such a Mac's DNS alone.
- **macOS: Crake's windows open in front.** Settings, New tunnel, the log and a tunnel's details
  opened behind the app you were in.
- **macOS: the Mac's own window buttons.** Close, minimise and zoom sit top left as in every Mac
  app, instead of Crake's header being drawn under them; Crake's own close button is gone there.
- **macOS: Crake shows as Crake in System Settings' background items,** with its icon, not under
  the developer's name.
- **macOS on Intel Macs too.** The installer and the Homebrew cask now carry Crake for both Apple
  Silicon and Intel.
- **Works with encrypted DNS (DNS over TLS).** A tunnel's own DNS is asked plainly, as it must be,
  even when the computer encrypts the rest; the log says once that it's on.
- **Settings → About has a "Buy me a coffee".** Crake is free and stays free; a coffee is a
  thank-you and unlocks nothing.

## 0.3.0 (2026-10-13)

- **OpenVPN 3: a second session for the same tunnel no longer stops both.** When a new session turns
  up (openvpn3's indicator reconnecting, say) it takes over from the old one, and the old one
  ending can't take the new one down.
- **"Start when you log in" works on macOS and Windows** (it did nothing there): a LaunchAgent on
  macOS, the user's Run key on Windows, as each system expects.
- **A tunnel that stops by itself says so, and why.** A notification tells you, with **Switch on**
  to sign in again. When an OpenVPN 3 server ends the session (many do after an hour or so), the
  log and the notification say the session expired and after how long, instead of only "the
  session is gone".

## 0.2.0 (2026-10-13)

- **Your first tunnel is easy to find.** With no tunnel yet, the panel says so and offers
  **Add a tunnel…**, while the bird peeks out of the grass now and then, looking for one. The
  tray's menu has **New tunnel…** too, on every system.
- **New tunnel shows it's still asking the gateway:** the dashed head turns, and after a moment
  the line says for how long. A slow gateway no longer looks like nothing is happening.
- **Tab** goes from New tunnel's name to its gateway, and Shift+Tab back.
- **packages.dorhawk.software** has a start page with the commands to add it. On a system with
  32-bit packages switched on, apt noted that the repository has none; fetch the sources file
  again to quiet it:
  `curl -fsSL https://packages.dorhawk.software/apt/dorhawk.sources | sudo tee /etc/apt/sources.list.d/dorhawk.sources >/dev/null`

## 0.1.0 (2026-10-13)

The first release. Crake connects to the VPNs you already have, and sends nothing through them
until a host needs it.

### What it does

- **Learns from DNS.** A name only the company's DNS knows is routed before the first packet.
  Names public DNS has never heard of are asked of your tunnels too.
- **Learns from silence.** A host that doesn't answer directly is tried through each tunnel. The
  one that answers gets it, and the log says so in a sentence. On Linux, apps that talk UDP are
  covered too.
- **Undo, always.** Every decision can be undone where it's shown. Sent direct, a host stays direct
  until you say otherwise.
- **Several tunnels at once,** in the order you set. When two answer for the same host, Crake asks
  you, takes the faster, or keeps to the order. Tunnels that can't be up together are refused
  with the reason, before they half-work.
- **Rules from IT.** A managed profile says what a tunnel may learn, or asks for a full tunnel.
  Crake shows it in plain words, and nobody can widen it.
- **Public name, private address.** When a company serves its own staff a different address for a
  public name, Crake asks the company's DNS and routes the private one.
- **Internal names stay internal.** With its tunnel off, a company's names fail at once instead of
  going to public DNS.
- **Networks that block UDP:** noticed, the tunnel runs over TCP on the same session, and the
  network is remembered for next time.
- **A tunnel's DNS that stops answering:** Crake says so, and names it answered before keep
  working.
- **Gateways that only let Cisco's client in:** Crake introduces itself as AnyConnect, and tells
  you it did.
- **IPv6** alongside IPv4: learned, routed, and refused rather than sent around a full tunnel
  that has none.
- **OpenVPN 3 profiles,** including sessions started elsewhere, and importing a `.ovpn` file.
- **New tunnel** finds out what the gateway speaks and tells you when its certificate runs out.
- **Passwords and certificates** live in your system's keyring, never in Crake's files.
- **Copy for helpdesk:** the day in plain text, with host names left out if you like.

### Protocols

Cisco AnyConnect (and ocserv) and OpenVPN 3 have been used against real gateways. GlobalProtect,
Ivanti Connect Secure (Pulse), Juniper, Fortinet, F5 and Array are spoken through openconnect and
marked Beta in the app until each has been.

### Where it runs

- **Ubuntu** 26.04, 24.04 and 22.04 and **Debian** 13 and 12: one `.deb`, from Crake's own apt
  repository at packages.dorhawk.software (see the README). On Ubuntu 22.04, sign in with a
  password or a certificate: its openconnect is too old for browser sign-in.
- **Fedora** 45, 44 and 43: an RPM, from the same repository with dnf.
- **Arch Linux:** a PKGBUILD for the AUR.
- **NixOS:** a flake with the package and a module (`services.crake.enable`).
- **Windows 11, preview:** an installer with openconnect included. It isn't code-signed yet, so
  Windows warns before installing it. The first connection to a host Crake has just learned fails
  once; the app's retry goes through.
- **macOS on Apple Silicon, preview:** a signed and notarized installer, also as a Homebrew cask
  (`brew install --cask dorhawk-software/tap/crake`, which brings openconnect along). It hasn't
  been tried on a real Mac yet.

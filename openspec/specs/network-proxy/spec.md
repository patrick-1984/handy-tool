# network-proxy

## Purpose

How Handy's own requests to the internet (updates, model downloads, LLM providers, online transcription) find their way through a proxy: the three proxy modes, the proxy and the setup script set in Windows, the sign-in, the sites reached directly, and the connection test. On Windows, HTTPS then goes through the bridge, a small helper inside Handy that opens a tunnel through the proxy and signs in to it. What is asked for and what happens with the answer belongs to the capability that sends the request.

## Requirements

### Requirement: The user decides how Handy reaches the internet

Handy on Windows SHALL send its requests the way the user chose on the Proxy page: with the Windows proxy settings (the default), through a manual proxy, or with no proxy. A changed choice SHALL count from the next request on.

#### Scenario: A new installation follows Windows

<!-- rule: H6-092 -->

- **WHEN** Handy runs for the first time
- **THEN** The proxy settings of Windows are used and the sign-in is the Windows account; the port field for a manual proxy already holds 8080.

#### Scenario: A manual proxy replaces the Windows settings

<!-- rule: Z7-006 -->

- **WHEN** The mode is Manual proxy and an address and a port are set
- **THEN** Only that proxy is used; the Windows settings are not looked at.

#### Scenario: A half-filled manual proxy falls back to the Windows settings

<!-- rule: Z7-008 -->

- **WHEN** The mode is Manual proxy but the address is empty or the port is 0
- **THEN** The Windows proxy settings are used, as in the mode Use Windows settings.
- **NEVER** Every request fails because of a half-filled form.

#### Scenario: No proxy means no proxy at all

<!-- rule: Z8-082 -->

- **WHEN** The mode is No proxy
- **THEN** Every request goes straight to the site, also when Windows or an environment variable such as HTTPS_PROXY names a proxy.
- **NEVER** A proxy the user switched off is still used.

#### Scenario: The first request after the start already uses the proxy settings

<!-- rule: D-211 -->

- **WHEN** Handy starts
- **THEN** The stored proxy settings are in force before the first request, such as the update check or a model list.
- **NEVER** The first requests go around the proxy.

#### Scenario: A change counts from the next request on

<!-- rule: Z8-068 -->

- **WHEN** A proxy setting is changed and stored
- **THEN** The next request already uses it, without a restart.
- **NEVER** The change works only after a restart.

#### Scenario: A port typed behind the address counts

<!-- rule: D-276 -->

- **WHEN** The proxy address is typed with a port behind it, such as proxy.example.com:3128
- **THEN** That port is used instead of the port field.

#### Scenario: An address without a chosen port gets port 8080

<!-- rule: Z4-010 -->

- **WHEN** A manual proxy address is typed and no port was ever set
- **THEN** Port 8080 is used.
- **NEVER** Port 0, which would switch the manual proxy off.

#### Scenario: A request before the settings are read follows Windows

<!-- rule: Z8-066 -->

- **WHEN** a request is made before the settings were read
- **THEN** It goes as in the mode Use Windows settings, without an address, user name or password of its own.
- **NEVER** A crash or a request past the proxy.

#### Scenario: A crash inside Handy does not lose the proxy settings

<!-- rule: Z8-067 -->

- **WHEN** A part of Handy crashed while it used the proxy settings
- **THEN** Later requests still get the last settings.
- **NEVER** All network functions stop working.

#### Scenario: Storing other settings leaves the proxy alone

<!-- rule: Z8-069 -->

- **WHEN** settings are stored and no proxy setting changed
- **THEN** The proxy settings stay as they are and no log line is written.
- **NEVER** A proxy line in the log for each saved setting.

#### Scenario: An unknown proxy mode is refused

<!-- rule: D-275 -->

- **WHEN** An unknown proxy mode is sent to the settings
- **THEN** An error is returned and the old mode stays.

### Requirement: Servers on this PC are reached without the proxy

On Windows, with a manual proxy or with a proxy or setup script that Windows uses for HTTPS, Handy SHALL reach servers under localhost, 127.x.x.x and ::1 directly, and SHALL use that proxy only for HTTPS requests to other computers. Without a manual proxy, a proxy named in an environment variable comes first and follows its own rules.

#### Scenario: A server on this PC is reached directly

<!-- rule: F-167 -->

- **WHEN** A request goes to this PC (localhost, 127.x.x.x or ::1) while Handy uses a Windows proxy for HTTPS or a manual proxy
- **THEN** It goes directly, never through that proxy. Without a manual proxy, a proxy named in an environment variable such as HTTP_PROXY comes first and follows its own rules (NO_PROXY).
- **NEVER** A local server becomes unreachable because of the company proxy.

#### Scenario: Only this PC counts as local, not the local network

<!-- rule: D-430 -->

- **WHEN** Handy decides whether an address is this PC
- **THEN** Localhost, 127.x.x.x and ::1 count as this PC; an address in the local network such as 192.168.1.10 does not and follows the proxy settings.

#### Scenario: The bridge itself goes directly to local addresses

<!-- rule: Z7-004 -->

- **WHEN** The bridge is asked for a way to this PC (localhost, 127.0.0.1, ::1)
- **THEN** It goes direct whatever proxy mode is set.
- **NEVER** Local servers are sent to the company proxy.

#### Scenario: Each address of a request is judged by itself

<!-- rule: Z8-083 -->

- **WHEN** A Windows proxy or a manual proxy is in use
- **THEN** Each address is checked by itself: HTTPS to another computer goes through the bridge, except a site that NO_PROXY names while the Windows proxy is used; this PC and plain HTTP are reached directly.
- **NEVER** A local speech server or LLM is asked through the proxy.

### Requirement: Sites on the exception list are reached directly, and only those

Handy SHALL reach the sites on the exception list in force (No proxy for on the Proxy page, or the list in Windows) without the proxy, and SHALL compare whole names, so that no other site slips past the proxy.

#### Scenario: An exception of the manual proxy goes directly

<!-- rule: Z7-007 -->

- **WHEN** The mode is Manual proxy and the site is on the list No proxy for
- **THEN** The site is reached directly.

#### Scenario: An exception in Windows goes directly when no script decides

<!-- rule: Z7-011 -->

- **WHEN** Windows has no usable setup script and the site is on the exception list in Windows
- **THEN** The site is reached directly.

#### Scenario: &lt;local> covers names without a dot

<!-- rule: F-173 -->

- **WHEN** The exception list contains &lt;local>, or entries separated by semicolons, commas or spaces
- **THEN** With &lt;local>, every name without a dot goes directly; each other entry is compared by itself, and capitals make no difference.

#### Scenario: An entry with a leading dot covers the domain and everything below it

<!-- rule: H5-030 -->

- **WHEN** an entry of the no-proxy list starts with a dot (.corp.example)
- **THEN** The domain itself and everything below it go direct; a port behind an entry is ignored.
- **NEVER** "notcorp.example" goes direct as well.

#### Scenario: An entry without a star must match the whole name

<!-- rule: Z8-096 -->

- **WHEN** An exception entry other than &lt;local> has neither a star nor a leading dot
- **THEN** It counts only for a site with exactly that name.
- **NEVER** corp.example also matches corp.example.com.

#### Scenario: A star stands for any run of characters

<!-- rule: Z8-097 -->

- **WHEN** an exception entry has one or more stars (10.*, *.corp.example)
- **THEN** Each star stands for any run of characters, also none, and the rest must fit from the first to the last letter.
- **NEVER** 110.1.2.3 matches 10.*.

### Requirement: The proxy, script and exceptions set in Windows are followed

In the mode Use Windows settings, Handy SHALL take the proxy, the setup script and the exceptions of the signed-in user from the Windows Settings, SHALL follow a change there without a restart, and SHALL connect directly when Windows names no proxy.

#### Scenario: Script, proxy and exceptions come from the Windows settings of the user

<!-- rule: Z2-087 -->

- **WHEN** The mode is Use Windows settings
- **THEN** The script address, the fixed proxy and the exceptions are those of the signed-in user in the Windows Settings; spaces around them are ignored.

#### Scenario: A change in Windows is followed within 30 seconds

<!-- rule: Z2-088 -->

- **WHEN** the user changes the proxy in Windows while Handy runs
- **THEN** Handy follows within 30 s without a restart; in between Windows is not asked again.
- **NEVER** Windows is asked at every connection.

#### Scenario: One proxy for all protocols is used for HTTPS

<!-- rule: Z2-078 -->

- **WHEN** Windows has one proxy for all protocols
- **THEN** Handy uses it for its https requests.

#### Scenario: With one proxy per protocol only the HTTPS one is used

<!-- rule: Z2-079 -->

- **WHEN** Windows names a proxy per protocol, one for HTTPS among them, such as http=a:80;https=b:443
- **THEN** The one for HTTPS is used.
- **NEVER** HTTPS requests go to the HTTP, FTP or SOCKS proxy.

#### Scenario: A SOCKS proxy beside the HTTPS proxy is not used

<!-- rule: Z2-080 -->

- **WHEN** Windows names a SOCKS proxy beside a proxy for HTTPS, such as https=b:443;socks=s:1080
- **THEN** The proxy for HTTPS is used, not the SOCKS one; a normal proxy whose host name begins with "socks" is used as usual.
- **NEVER** Handy speaks HTTP to the SOCKS server.

#### Scenario: Automatic detection alone counts as no proxy

<!-- rule: F-187 -->

- **WHEN** In Windows only "Automatically detect settings" is on, without a script address or a proxy
- **THEN** Handy treats it as no proxy and does not search the network for one.

#### Scenario: A proxy without a port gets port 80

<!-- rule: Z2-084 -->

- **WHEN** The proxy set in Windows has no port
- **THEN** Port 80 is used.

#### Scenario: A list of proxies is read entry by entry

<!-- rule: Z2-077 -->

- **WHEN** the Windows proxy text holds several entries
- **THEN** They are cut at ";" or at a space, and empty ones are left out.

#### Scenario: The last part of an IPv6 address is not taken for a port

<!-- rule: Z2-083 -->

- **WHEN** the proxy is an IPv6 address
- **THEN** A port is read only after the "]"; the last part of a bare IPv6 address is never taken for a port.

#### Scenario: An empty proxy field means a direct connection

<!-- rule: Z2-082 -->

- **WHEN** the proxy text is empty
- **THEN** There is no proxy and Handy connects directly.

#### Scenario: Missing Windows values count as empty

<!-- rule: Z2-085 -->

- **WHEN** Windows has no value for the PAC address, the proxy or the exceptions
- **THEN** The field counts as empty.
- **NEVER** A crash at start.

#### Scenario: Handy goes on when Windows does not give its settings

<!-- rule: Z2-086 -->

- **WHEN** Windows does not give its proxy settings
- **THEN** Handy goes on as if no proxy were set.
- **NEVER** Every online function fails.

#### Scenario: A crash while reading the Windows proxy does not stop online functions

<!-- rule: Z2-269 -->

- **WHEN** A part of Handy crashed while it read the Windows proxy
- **THEN** Later connections still get the proxy settings.
- **NEVER** Every online function fails until a restart.

### Requirement: A setup script decides the way for each site

When Windows names a setup script (a PAC file), Handy SHALL ask it for each site and SHALL try the proxies and direct connections it names in the order of the script. When the script cannot be used, the fixed Windows proxy SHALL be used instead.

#### Scenario: The answer of the script beats the fixed proxy

<!-- rule: Z7-009 -->

- **WHEN** Windows has both a PAC script and a fixed proxy
- **THEN** The answer of the script counts and the fixed proxy and the bypass list are not looked at.

#### Scenario: The next proxy of the script is tried when one cannot be reached

<!-- rule: Z7-019 -->

- **WHEN** the PAC script names several proxies and the first cannot be reached
- **THEN** The next one is tried in the order of the script.

#### Scenario: DIRECT is tried at its place in the list

<!-- rule: Z7-020 -->

- **WHEN** The script names DIRECT in its list, for example "PROXY a:8080; DIRECT"
- **THEN** A direct connection is tried at that place in the order, here only when the proxy a cannot be reached; when it fails, the next entry follows.

#### Scenario: A site the script sends around the proxy goes directly

<!-- rule: Z2-100 -->

- **WHEN** the script answers DIRECT, or Windows says that this site goes around the proxy
- **THEN** This entry means a direct connection, at its place in the order.

#### Scenario: A broken script is replaced by the fixed Windows proxy

<!-- rule: Z7-010 -->

- **WHEN** The script cannot be fetched or run
- **THEN** A line in the log names the script address, and the Windows exception list and the fixed Windows proxy are used instead; without a fixed proxy Handy connects directly.
- **NEVER** Every online request fails because of a broken script, or the log gives no hint.

#### Scenario: A script that does not answer is given up after 20 seconds

<!-- rule: Z2-105 -->

- **WHEN** The script gives no answer within 20 s
- **THEN** The log says "timed out", and the connection goes on with the fixed proxy or directly.

#### Scenario: SOCKS entries of a script are left out

<!-- rule: Z2-101 -->

- **WHEN** the script names a SOCKS proxy and something else
- **THEN** The SOCKS entry is left out and the others are used in their order.

#### Scenario: A script with only SOCKS proxies is named in the log

<!-- rule: Z2-102 -->

- **WHEN** the script names only SOCKS proxies
- **THEN** The log says that the script names only SOCKS proxies, which Handy cannot use.

#### Scenario: A script that names nothing means a direct connection

<!-- rule: Z2-103 -->

- **WHEN** the script worked and named nothing at all
- **THEN** Handy goes direct.

#### Scenario: An answer of the script is kept for 5 minutes

<!-- rule: Z2-090 -->

- **WHEN** the same site is asked again within 5 minutes
- **THEN** The kept answer is used; after that the script runs again.
- **NEVER** The script runs at every connection.

#### Scenario: A kept answer counts for one site and port only

<!-- rule: Z2-089 -->

- **WHEN** a PAC script gave an answer for one site
- **THEN** The answer is kept for this script address, site and port only.
- **NEVER** The way to an internal server is used for another site.

#### Scenario: The script is asked with the address a browser would show it

<!-- rule: Z2-093 -->

- **WHEN** a PAC script is asked about a site
- **THEN** It gets "https://host/", with ":port" only when the port is not 443.
- **NEVER** A script that compares whole addresses does not match.

#### Scenario: An IPv6 address is given to the script in brackets

<!-- rule: Z2-092 -->

- **WHEN** a PAC script is asked about an IPv6 address
- **THEN** The address is put in brackets.

#### Scenario: The script file is fetched without a proxy

<!-- rule: Z2-096 -->

- **WHEN** the PAC script itself is fetched
- **THEN** It is fetched directly, without a proxy.
- **NEVER** The proxy is needed to find out the proxy.

#### Scenario: A sign-in for the script file is done with the Windows account

<!-- rule: Z2-099 -->

- **WHEN** the server of the PAC script asks for a sign-in
- **THEN** Windows signs in with the user's account and no window appears.
- **NEVER** The script is unusable in a company network.

### Requirement: Looking up the way with a script never harms Handy

A look-up with a setup script that fails, ends late or is answered in an unusual way SHALL neither crash Handy nor leave Windows resources behind.

#### Scenario: Only "done" or "error" ends the wait for the script

<!-- rule: Z2-095 -->

- **WHEN** Windows reports another step of the look-up
- **THEN** Handy goes on waiting; only "done" and "error" end the wait.
- **NEVER** A half-finished look-up counts as failed.

#### Scenario: Without the Windows look-up service the fixed proxy is used

<!-- rule: Z2-097 -->

- **WHEN** The part of Windows that runs setup scripts (WinHTTP) cannot be started
- **THEN** The look-up ends with "WinHTTP is not available"; the fixed proxy or the direct way is used.

#### Scenario: A failed start of a look-up leaves nothing open

<!-- rule: Z2-098 -->

- **WHEN** Windows cannot make a proxy resolver
- **THEN** The session is closed and the look-up fails with the error code.
- **NEVER** One open handle more with every connection.

#### Scenario: Every look-up is cleaned up, also after a time-out

<!-- rule: Z2-106 -->

- **WHEN** a look-up ends in any way, also by time-out
- **THEN** Its Windows handles are closed and a look-up still running is cancelled.

#### Scenario: A late answer after a time-out does no harm

<!-- rule: Z2-107 -->

- **WHEN** a look-up timed out and Windows reports back later
- **THEN** The memory of the look-up is still there for that late call.
- **NEVER** Handy crashes some time after a slow proxy script.

#### Scenario: A call from Windows without look-up data is ignored

<!-- rule: Z2-094 -->

- **WHEN** Windows calls back without the data of a look-up
- **THEN** The call is ignored.
- **NEVER** A crash.

### Requirement: Proxy variables of the environment keep working

In the mode Use Windows settings, Handy SHALL respect the usual environment variables: HTTPS_PROXY, HTTP_PROXY and ALL_PROXY name a proxy for updates, model downloads and LLM providers, and NO_PROXY names the sites reached directly.

#### Scenario: A proxy variable comes before the Windows proxy

<!-- rule: D-432 -->

- **WHEN** The mode is Use Windows settings, HTTPS_PROXY names a proxy, and Handy looks for an update, downloads a model or asks an LLM provider
- **THEN** That proxy is used and the Windows proxy is not looked at.

#### Scenario: Six variable names count, empty ones do not

<!-- rule: K2-148 -->

- **WHEN** Handy looks whether a proxy variable is set
- **THEN** HTTPS_PROXY, HTTP_PROXY and ALL_PROXY count, in capital or small letters; an empty one or one with only spaces counts as not set.
- **NEVER** An empty variable switches off the proxy of Windows.

#### Scenario: NO_PROXY sites are reached directly beside the Windows proxy

<!-- rule: Z8-072 -->

- **WHEN** The Windows proxy is used and the variable NO_PROXY (or else no_proxy) names sites
- **THEN** These sites are reached directly.
- **NEVER** A site that worked directly now goes through the proxy.

#### Scenario: NO_PROXY=* sends every site directly

<!-- rule: Z8-073 -->

- **WHEN** The mode is Use Windows settings and NO_PROXY is "*"
- **THEN** Every site is reached directly.

#### Scenario: Three ways of writing a domain mean the same

<!-- rule: Z8-074 -->

- **WHEN** The Windows proxy is used and a NO_PROXY entry is written as corp.example, .corp.example or *.corp.example
- **THEN** All three mean the same: the name itself and everything below it.
- **NEVER** One way of writing it is silently ignored.

#### Scenario: Only whole parts of a name match

<!-- rule: Z8-075 -->

- **WHEN** the site is notcorp.example and NO_PROXY names corp.example
- **THEN** It does not match: only whole name parts count; capitals make no difference.
- **NEVER** A foreign site is reached past the proxy.

#### Scenario: A port in an entry is ignored

<!-- rule: Z8-076 -->

- **WHEN** The Windows proxy is used and a NO_PROXY entry carries a port (svc:8443)
- **THEN** The port is ignored and the name counts; an IPv6 address is not cut at its last colon.
- **NEVER** The entry never matches.

#### Scenario: IP addresses are compared as addresses, not as text

<!-- rule: Z8-077 -->

- **WHEN** the site is an IP address
- **THEN** It is compared as an address with the entries, never as text, so 10.0.0.50 does not match 10.0.0.5.
- **NEVER** An address matches by its last letters.

#### Scenario: An entry can name a whole network

<!-- rule: Z8-078 -->

- **WHEN** a NO_PROXY entry is a network such as 10.0.0.0/8 or fd00::/8
- **THEN** Every address in that network is reached directly; without a /number only that one address.

#### Scenario: A broken network entry matches nothing

<!-- rule: Z8-079 -->

- **WHEN** a NO_PROXY network has a broken number (10.0.0.0/x) or a broken address
- **THEN** That entry matches nothing; the others still count.
- **NEVER** Everything is reached directly or Handy crashes.

#### Scenario: Extreme network sizes are read safely

<!-- rule: Z8-080 -->

- **WHEN** The Windows proxy is used and a NO_PROXY network ends in /0 or in a number that is too large
- **THEN** /0 covers all addresses of that kind; a number above 32 (IPv4) or 128 (IPv6) means one single address.
- **NEVER** Handy crashes.

#### Scenario: IPv4 and IPv6 entries do not match each other

<!-- rule: Z8-081 -->

- **WHEN** an IPv4 site is compared with an IPv6 entry or the other way round
- **THEN** It does not match.

### Requirement: Handy signs in to a proxy that asks for it

When a proxy asks for a sign-in, Handy SHALL sign in with the Windows account or with the stored user name and password, as the user chose, using the methods the proxy offers. Without being asked it SHALL send no account data.

#### Scenario: Negotiate is tried first, then NTLM, then Basic

<!-- rule: F-182 -->

- **WHEN** The proxy offers several sign-in methods
- **THEN** Handy tries them in the order Negotiate, NTLM, Basic and leaves out those the proxy does not offer.

#### Scenario: Nothing is sent before the proxy asks

<!-- rule: Z7-037 -->

- **WHEN** the first request goes to the proxy
- **THEN** It carries no sign-in; the sign-in follows only after the proxy has asked.
- **NEVER** The account is offered to a proxy that did not ask.

#### Scenario: A stored user name signs in, otherwise the Windows account

<!-- rule: Z7-052 -->

- **WHEN** The proxy asks for Negotiate or NTLM
- **THEN** Handy signs in with the stored user name and password when the user chose that and a name is stored, otherwise with the Windows account Handy runs under.

#### Scenario: Choosing the Windows account keeps the stored password for later

<!-- rule: Z4-265 -->

- **WHEN** The proxy sign-in "Windows account" is chosen
- **THEN** The account Handy runs under is used from the next request on; a stored user name and password stay stored.

#### Scenario: Choosing user name and password uses them from the next request on

<!-- rule: Z4-266 -->

- **WHEN** The proxy sign-in "user name and password" is chosen
- **THEN** The stored user name and password are used from the next request on; as long as no user name is stored, Handy goes on with the Windows account.
- **NEVER** The Windows account is still sent although a user name is stored.

#### Scenario: With the Windows account no stored password is sent

<!-- rule: Z8-064 -->

- **WHEN** the proxy sign-in is "Windows account", or "user name and password" without a user name
- **THEN** No stored password is used.
- **NEVER** A password is sent although the user chose the Windows account.

#### Scenario: A user name with an empty password is still used

<!-- rule: Z8-065 -->

- **WHEN** the sign-in is by user name and the password is empty
- **THEN** The user name is used with an empty password.
- **NEVER** The sign-in is skipped.

#### Scenario: DOMAIN\user and user@domain both work

<!-- rule: H5-031 -->

- **WHEN** The user name for NTLM or Negotiate is entered as DOMAIN\user or as user@domain
- **THEN** The first is split into domain and user; the second is handed over whole.
- **NEVER** The domain is lost and the proxy refuses a correct password.

#### Scenario: Basic sends user name and password as UTF-8

<!-- rule: Z7-049 -->

- **WHEN** Basic is used
- **THEN** User name and password are sent as one base64 text with a colon between them, in UTF-8.

#### Scenario: Without a user name the message says where to enter one

<!-- rule: Z7-043 -->

- **WHEN** The proxy offers only Basic and no user name is in use
- **THEN** Basic is not tried, and the reason names the proxy and says that user name and password are entered in Advanced > Proxy.
- **NEVER** A bare refusal with no way to fix it.

#### Scenario: The offered methods are found however the proxy lists them

<!-- rule: Z7-025 -->

- **WHEN** a proxy offers several sign-in methods in one or in several header lines
- **THEN** Negotiate, NTLM and Basic are recognised in any letter case, each once; other methods (Digest, Bearer) are not.

#### Scenario: After a failed method the next one gets a fresh connection

<!-- rule: Z7-044 -->

- **WHEN** a sign-in method failed and the proxy closed the connection
- **THEN** The next method runs on a new connection to the same proxy.

#### Scenario: The last failed method gives the reason

<!-- rule: Z7-045 -->

- **WHEN** several sign-in methods are tried and all fail
- **THEN** The reason of the last one tried is reported; the hint to enter a user name only shows when nothing else failed before it.

#### Scenario: An unknown sign-in method is named in the reason

<!-- rule: Z7-047 -->

- **WHEN** the proxy offers only methods Handy does not know
- **THEN** The reason lists what the proxy offered.

#### Scenario: A refused password is said clearly and never repeated

<!-- rule: Z7-050 -->

- **WHEN** the proxy answers 407 again after Basic
- **THEN** The reason says that the user name or password was not accepted.
- **NEVER** The password is repeated in the message.

#### Scenario: A refused site is not blamed on the password

<!-- rule: Z7-051 -->

- **WHEN** the proxy accepts Basic but refuses the site (403, 502)
- **THEN** The reason quotes the status line and does not blame the password.

#### Scenario: A refused Windows sign-in says which account was used

<!-- rule: Z7-056 -->

- **WHEN** the proxy refuses the Windows sign-in without a new challenge
- **THEN** The reason names the method and whether the Windows account or the stored user name was used.

#### Scenario: An unknown sign-in choice is refused

<!-- rule: Z4-267 -->

- **WHEN** An unknown proxy sign-in is sent
- **THEN** An error names it and the old choice stays.

### Requirement: A Windows sign-in is one exchange on one connection

A sign-in with Negotiate or NTLM takes several messages. Handy SHALL send them as one exchange over one connection to the proxy, SHALL read each answer of the proxy completely, and SHALL stop after a fixed number of rounds.

#### Scenario: The answer to a challenge goes over the same connection

<!-- rule: Z7-054 -->

- **WHEN** the proxy answers a Windows sign-in with a challenge and keeps the connection
- **THEN** The next step answers on the same connection.
- **NEVER** NTLM starts anew on another connection.

#### Scenario: All messages belong to one exchange

<!-- rule: Z4-276 -->

- **WHEN** A sign-in needs several messages (NTLM takes three)
- **THEN** They all belong to one exchange.
- **NEVER** Each message starts a new exchange and the proxy refuses for ever.

#### Scenario: The first message is made without a challenge

<!-- rule: Z4-275 -->

- **WHEN** A proxy asks for a Windows sign-in
- **THEN** The first message is made without a challenge, for the Windows account or for the given user name and password.

#### Scenario: The next message is made from the challenge of the proxy

<!-- rule: Z4-274 -->

- **WHEN** A proxy answers the first sign-in message with a challenge
- **THEN** The next message is made from that challenge, complete and unchanged.
- **NEVER** The same first message is sent again and the proxy refuses.

#### Scenario: The challenge is found among other methods in the same line

<!-- rule: Z7-026 -->

- **WHEN** the proxy sends its challenge in a header shared with other methods
- **THEN** Only the part with the asked method and exactly one token is taken; a method without a token is no challenge.
- **NEVER** The realm text of Basic is taken as a challenge.

#### Scenario: A refusal page sent in chunks is read to its end

<!-- rule: Z7-033 -->

- **WHEN** the page of a 407 is sent in chunks
- **THEN** It is read to its end, with trailers, and the same connection carries the sign-in.
- **NEVER** NTLM fails because the connection changed between its steps.

#### Scenario: A refusal page with a known length is read, then the connection goes on

<!-- rule: Z7-035 -->

- **WHEN** a 407 has a Content-Length of at most 1 MB
- **THEN** That many bytes are read and the connection is used again; without a length the connection is given up.

#### Scenario: A refusal page over 1 MB is not read to the end

<!-- rule: Z7-034 -->

- **WHEN** the page of a 407 is larger than 1 MB
- **THEN** It is not read to the end and the connection is not used again.

#### Scenario: Exactly the refusal page is skipped, never the next answer

<!-- rule: Z7-031 -->

- **WHEN** the body of a refusal is thrown away
- **THEN** Exactly its length is read, never a byte of the next answer; an early end is an error.
- **NEVER** The next answer of the proxy is read from the wrong place.

#### Scenario: An endless line in a refusal page ends the connection

<!-- rule: Z7-030 -->

- **WHEN** a line that gives the size of a piece, or a line after the last piece, is longer than 32 KB in the body of a refusal
- **THEN** Reading stops with an error and the connection is not used again.

#### Scenario: A connection the proxy closes is not used again

<!-- rule: Z7-032 -->

- **WHEN** a proxy answers 407 with Connection: close, or as HTTP/1.0 without keep-alive
- **THEN** The next step opens a new connection.
- **NEVER** A sign-in is written to a connection the proxy has closed.

#### Scenario: A proxy that hangs up in the middle is named as the reason

<!-- rule: Z7-055 -->

- **WHEN** the proxy sends a challenge and closes the connection
- **THEN** The sign-in fails with exactly that reason and the next method gets a new connection.

#### Scenario: A sign-in ends after five requests at most

<!-- rule: Z7-053 -->

- **WHEN** a Windows sign-in needs several rounds
- **THEN** At most five requests are sent, then it fails with 'did not finish'.
- **NEVER** An endless exchange with a broken proxy.

#### Scenario: Another answer during the sign-in is quoted

<!-- rule: Z7-057 -->

- **WHEN** the proxy answers a Windows sign-in with another status than 2xx or 407
- **THEN** The reason quotes its status line.

#### Scenario: A refusal by Windows is shown with the text of Windows

<!-- rule: Z4-280 -->

- **WHEN** Windows refuses the sign-in (wrong password, account locked)
- **THEN** The error has the text of Windows.
- **NEVER** Only a number, or no reason.

#### Scenario: No further message from Windows does not crash Handy

<!-- rule: Z4-277 -->

- **WHEN** Windows makes no further message for the sign-in
- **THEN** An empty message is given back.
- **NEVER** Handy ends on an empty pointer.

#### Scenario: The memory of each message is given back

<!-- rule: Z4-278 -->

- **WHEN** Windows made a message for the sign-in
- **THEN** Its memory is given back once after it was copied.
- **NEVER** Handy grows with every connection behind the proxy.

#### Scenario: The sign-in data in Windows are released after each connection

<!-- rule: Z4-281 -->

- **WHEN** A connection through the proxy is made or failed
- **THEN** The sign-in data held by Windows for it are given back.
- **NEVER** They pile up while Handy runs.

### Requirement: On Windows the proxy password is stored encrypted and never shown

Handy SHALL keep the password entered in the password field of the Proxy page on Windows only encrypted for the current Windows account, SHALL never write it to the log or show it again, and SHALL say so when Windows cannot encrypt it.

#### Scenario: The settings file holds only the encrypted password

<!-- rule: D-270 -->

- **WHEN** A proxy password is stored on Windows
- **THEN** The settings file holds it only encrypted for this Windows account, with dpapi: in front.
- **NEVER** The readable password is in the settings file.

#### Scenario: A password that cannot be encrypted is not stored

<!-- rule: F-174 -->

- **WHEN** Windows cannot encrypt the proxy password
- **THEN** Nothing is stored, the password stored before stays, the log has a warning and the Proxy page gets an error.
- **NEVER** The password is written in plain text, or an empty one is stored without a word.

#### Scenario: The page says when the password was not saved

<!-- rule: G-181 -->

- **WHEN** Storing the password fails
- **THEN** The line "The password could not be saved." appears below the field.
- **NEVER** The user believes the password was saved.

#### Scenario: The password shows as *** in every log or print-out

<!-- rule: D-273 -->

- **WHEN** The proxy settings are written to a log or printed
- **THEN** The password shows as ***.

#### Scenario: The log names mode, address and port, never the account

<!-- rule: Z8-070 -->

- **WHEN** the proxy setting changes
- **THEN** The log names the mode and, in manual mode, address and port.
- **NEVER** User name or password in the log.

#### Scenario: Leaving the password box empty keeps the stored password

<!-- rule: G-179 -->

- **WHEN** the password box is left empty
- **THEN** The stored password is kept; only Forget deletes it.
- **NEVER** Leaving the field or the page wipes the password.

#### Scenario: A stored password is announced but not shown

<!-- rule: G-180 -->

- **WHEN** a proxy password is stored
- **THEN** The box says "Saved (type to replace)" and a Forget button is there; the password itself is not shown.

#### Scenario: Forget removes the stored password

<!-- rule: H5-029 -->

- **WHEN** Forget is pressed beside the password box
- **THEN** The stored password is deleted and no longer used.
- **NEVER** The old password goes on being used.

#### Scenario: The box is emptied after storing, but not a newer entry

<!-- rule: Z8-257 -->

- **WHEN** a proxy password was stored
- **THEN** The box is emptied, but not when the user typed something else meanwhile; then the page shows that one is stored.
- **NEVER** The newer entry is lost.

#### Scenario: A failed try keeps the typed password, a good one clears the error

<!-- rule: Z8-256 -->

- **WHEN** a proxy password is stored after an earlier try had failed
- **THEN** The error line goes; after a failure the typed password stays in the box for another try.
- **NEVER** An old error next to a stored password.

#### Scenario: A stored password that is not encrypted is not used

<!-- rule: D-271 -->

- **WHEN** The settings file on Windows holds a proxy password that is not encrypted
- **THEN** It is not used.

#### Scenario: A damaged stored password counts as none

<!-- rule: Z8-098 -->

- **WHEN** the stored proxy password was damaged and is no valid base64
- **THEN** It counts as no password; Handy goes on.
- **NEVER** A crash at the start, or a wrong password is sent.

#### Scenario: A stored password that was cut off is not used

<!-- rule: Z8-101 -->

- **WHEN** the stored password text is cut so that one letter is left over
- **THEN** It counts as unreadable.
- **NEVER** A password with a wrong last character is sent.

#### Scenario: A password stored by an earlier version still works

<!-- rule: Z8-099 -->

- **WHEN** a proxy password stored by an earlier version is read
- **THEN** The usual base64 letters (with + and /) are understood, so it can still be used.
- **NEVER** The user must type the password again after an update.

#### Scenario: Line breaks or missing = signs in the stored text do no harm

<!-- rule: Z8-100 -->

- **WHEN** the stored password text has line breaks or its closing = signs are missing
- **THEN** It is read all the same.

#### Scenario: The working copy of the password is cleared after use

<!-- rule: F-188 -->

- **WHEN** Handy has handed the password to Windows for a sign-in
- **THEN** Handy's own copy made for this sign-in is overwritten.

### Requirement: No other program can use the signed-in way

The bridge SHALL listen on this PC only and SHALL serve only requests that carry the secret token of the current run, so that a program without that token cannot use Handy's sign-in at the company proxy through the bridge.

#### Scenario: The bridge listens on this PC only

<!-- rule: F-176 -->

- **WHEN** The bridge starts
- **THEN** It listens on 127.0.0.1 only, on a free port.
- **NEVER** Another PC can use it.

#### Scenario: A program without the token is refused

<!-- rule: F-177 -->

- **WHEN** Another program on this PC uses the bridge without its token
- **THEN** It is refused.
- **NEVER** It gets through the bridge and uses Handy's sign-in at the company proxy.

#### Scenario: Handy shows the bridge the token of this run

<!-- rule: Z8-084 -->

- **WHEN** Handy talks to its own bridge on this computer
- **THEN** It signs in with the token of this run.
- **NEVER** Another program on the PC could use the signed-in proxy.

#### Scenario: The log has the port but never the token

<!-- rule: K4-119 -->

- **WHEN** The proxy bridge has started
- **THEN** The log has its port, never its token; every start makes a new random token.
- **NEVER** A program that reads the log uses the bridge with the Windows sign-in of the user.

#### Scenario: The bridge opens tunnels only

<!-- rule: F-179 -->

- **WHEN** A request with the right token asks the bridge for anything else than a tunnel (CONNECT)
- **THEN** It is refused with status 405.

### Requirement: A proxy that says no is not bypassed

When a proxy refuses the sign-in or the site, Handy SHALL report that refusal and SHALL NOT try another proxy or a direct way. Only a proxy that cannot be reached at all SHALL be skipped.

#### Scenario: A refusal ends the attempt

<!-- rule: Z7-021 -->

- **WHEN** a proxy answers but refuses the sign-in or the site
- **THEN** The tunnel fails with that reason; no other proxy and no direct way is tried.
- **NEVER** The request slips past a proxy that said no.

#### Scenario: A refusal without a sign-in question is reported at once

<!-- rule: Z7-041 -->

- **WHEN** the proxy answers the first request with something else than 2xx or 407 (403 for example)
- **THEN** The tunnel fails at once and the reason quotes the proxy and its status line; no sign-in is tried.

#### Scenario: The reason of a refusal is kept

<!-- rule: F-180 -->

- **WHEN** The proxy refuses to open the way to a site
- **THEN** The request fails; the proxy's own reason is in the log and is what the connection test shows.
- **NEVER** The reason of the proxy is lost.

#### Scenario: The error lists every proxy that could not be reached

<!-- rule: Z7-022 -->

- **WHEN** no proxy of the list can be reached
- **THEN** The error lists every attempt with its address and reason.
- **NEVER** Only the last attempt is named.

### Requirement: Waiting for a proxy or site has an end

Handy SHALL give up connecting and waiting for the answer of a proxy after fixed times, SHALL try every address a name has, and SHALL say which connection failed. When the bridge cannot run, requests SHALL still go out without it.

#### Scenario: An address that does not answer is given up after 15 seconds

<!-- rule: F-178 -->

- **WHEN** A proxy or site cannot be reached
- **THEN** Each of its network addresses is given up after 15 s.

#### Scenario: A silent proxy is given up after 30 seconds

<!-- rule: Z7-040 -->

- **WHEN** the proxy is connected but does not answer
- **THEN** Waiting ends after 30 s without a byte.
- **NEVER** A request hangs for ever on a dead proxy.

#### Scenario: Every address of a name is tried

<!-- rule: Z7-015 -->

- **WHEN** a host name has several addresses and the first does not answer
- **THEN** The next address is tried; the error shown is that of the last one.
- **NEVER** A server with a dead IPv6 address counts as unreachable.

#### Scenario: A failed direct connection names the site

<!-- rule: Z7-018 -->

- **WHEN** a direct connection fails
- **THEN** The reason names the site and the system error.

#### Scenario: The reason says whether sending or the answer failed

<!-- rule: Z7-039 -->

- **WHEN** sending to the proxy or reading its answer fails
- **THEN** The reason says whether the connection or the answer of the proxy failed.

#### Scenario: A direct connection clears the notes about the last proxy

<!-- rule: Z7-017 -->

- **WHEN** no proxy applies to the site
- **THEN** The bridge connects directly and clears the kept error and sign-in method.

#### Scenario: Requests go out also when the bridge cannot start

<!-- rule: K2-147 -->

- **WHEN** The bridge cannot be started, for example because no local port is free
- **THEN** A warning is in the log; updates, model downloads and LLM requests go the ordinary way with the fixed proxy of Windows and without a sign-in, so proxies that ask for none still work.
- **NEVER** Handy does not start, or every online function stops.

### Requirement: The tunnel passes on every byte, both ways, to the end

While both ends of a tunnel stay connected, the bridge SHALL pass on all bytes once and in order in both directions, with at most 64 KB waiting each way. When the server ends its answer, the bytes already received SHALL go to the client before the tunnel closes. After the client has finished sending, the answer SHALL have up to 120 seconds.

#### Scenario: A partly accepted piece is continued, not lost or doubled

<!-- rule: Z7-060 -->

- **WHEN** The other side takes only part of the data and both ends stay connected
- **THEN** The rest is kept and sent next, in order.
- **NEVER** Bytes are lost or doubled in a long upload.

#### Scenario: The end of an answer arrives before the tunnel closes

<!-- rule: Z7-062 -->

- **WHEN** The server ends its side of the tunnel after its answer, and the client still reads
- **THEN** All bytes the bridge has received go to the client first, then both sides are closed. After the client has finished sending, this takes at most 120 seconds.
- **NEVER** The end of an answer that the bridge has already received is cut off while the client still reads it in time.

#### Scenario: The end of an upload is announced only after its last byte

<!-- rule: Z7-061 -->

- **WHEN** Handy's request has sent everything and closes its sending side, also while data still wait for the server
- **THEN** The waiting data are passed on first, then the server is told that nothing more comes; the way back stays open.

#### Scenario: A late answer still arrives after the upload ended

<!-- rule: F-184 -->

- **WHEN** A request has closed its sending side and waits for the answer
- **THEN** The bridge keeps the way back open for up to 120 s.
- **NEVER** A late answer is cut off within that time.

#### Scenario: A slow answer is not cut after 30 seconds

<!-- rule: Z7-048 -->

- **WHEN** a tunnel is open
- **THEN** The 30 s limit for silence is lifted.
- **NEVER** A slow answer of an online engine is cut after 30 s.

#### Scenario: A short pause of the network does not end the tunnel

<!-- rule: Z7-066 -->

- **WHEN** a direction of the tunnel has nothing to read or cannot take more at the moment
- **THEN** It is tried again later; a pause alone never ends the tunnel, only a real error, a closed side or the 120 s limit does.
- **NEVER** A short pause of the network cuts an upload.

#### Scenario: A big download reaches a slow reader complete

<!-- rule: K4-120 -->

- **WHEN** A big file comes through the tunnel and the client reads slower than the server sends
- **THEN** New data is read only when the last piece was passed on, so all bytes arrive once and in order and the memory does not grow.
- **NEVER** A download of several GB fills the memory or arrives damaged.

#### Scenario: At most 64 KB per direction is held in memory

<!-- rule: Z7-059 -->

- **WHEN** large data flows through the tunnel
- **THEN** At most 64 KB per direction is held; new data is read only when the previous part is written.
- **NEVER** Memory grows with a long upload.

#### Scenario: Sending and receiving run side by side

<!-- rule: Z7-068 -->

- **WHEN** both sides send at the same time
- **THEN** Each round serves the client's data first, then the server's; neither waits for the other to finish.
- **NEVER** An upload stops the answer.

#### Scenario: A side that stops reading does not hold up the other direction

<!-- rule: Z7-058 -->

- **WHEN** One side of an open tunnel stops reading
- **THEN** The data in the other direction go on flowing.

#### Scenario: The first bytes behind the proxy's yes are kept

<!-- rule: Z7-029 -->

- **WHEN** the proxy sends tunnel data right behind its 200 answer
- **THEN** The head is read byte by byte up to the empty line, so the first bytes of the tunnel are not swallowed.
- **NEVER** The encrypted connection breaks at its first bytes.

#### Scenario: Any success answer (2xx) opens the tunnel

<!-- rule: Z7-038 -->

- **WHEN** the proxy answers with any 2xx
- **THEN** The tunnel is open and no body is read.
- **NEVER** Handy waits for a body that never comes.

#### Scenario: Small packets are sent at once

<!-- rule: Z7-016 -->

- **WHEN** a connection for a tunnel is open
- **THEN** Small packets are sent at once, without waiting to be collected.

#### Scenario: A finished request does not hold the tunnel longer than 120 seconds

<!-- rule: Z7-063 -->

- **WHEN** the client has finished sending and 120 s have passed
- **THEN** The tunnel ends, also when the client stopped reading in the middle.
- **NEVER** A tunnel stays open for ever.

#### Scenario: A cancelled request is closed at the proxy too

<!-- rule: Z7-069 -->

- **WHEN** A request is broken off, for example with Cancel
- **THEN** The end is passed on and the connection to the server or proxy is closed, after 120 s at the latest.
- **NEVER** Tunnels pile up at the company proxy.

#### Scenario: When one side breaks, both connections are closed

<!-- rule: Z7-065 -->

- **WHEN** one side of the tunnel breaks
- **THEN** Both connections are closed.

#### Scenario: An idle tunnel uses almost no processor time

<!-- rule: Z7-064 -->

- **WHEN** nothing moves in an open tunnel
- **THEN** The pause doubles from 1 ms up to 50 ms and falls back at the first byte.
- **NEVER** An idle tunnel keeps a processor core busy.

### Requirement: Answers and requests around the tunnel are read strictly

The bridge SHALL send the proxy a plain, standard tunnel request, SHALL read answers however their header names are written, and SHALL treat anything broken, endless or cut off as a failure, never as a success.

#### Scenario: The tunnel request names the site and the program, nothing more

<!-- rule: Z7-036 -->

- **WHEN** Handy asks the proxy for a tunnel
- **THEN** It sends CONNECT host:port as HTTP/1.1 with Host, User-Agent: Handy and Proxy-Connection: Keep-Alive.
- **NEVER** The version of Handy is sent, or the name of the user before the proxy has asked.

#### Scenario: A target needs a name and a port

<!-- rule: Z7-013 -->

- **WHEN** A tunnel request names its target
- **THEN** Name and port are split at the last colon, and the brackets of an IPv6 address are removed; a target without a port, or with a port that is no number, is refused.

#### Scenario: An IPv6 target is written in brackets

<!-- rule: Z7-014 -->

- **WHEN** the target of a tunnel is an IPv6 address
- **THEN** It is written in square brackets in the request to the proxy.

#### Scenario: Header names are read in any spelling

<!-- rule: Z7-023 -->

- **WHEN** a proxy writes header names with other capital letters or spaces
- **THEN** They are read all the same; a line without a colon is ignored.

#### Scenario: An answer that is not HTTP counts as a failure

<!-- rule: Z7-024 -->

- **WHEN** a proxy answers with something that is no HTTP status line
- **THEN** It counts as status 0, so the tunnel fails with the line it sent.
- **NEVER** It counts as success.

#### Scenario: A head longer than 32 KB is refused

<!-- rule: Z7-027 -->

- **WHEN** A request to the bridge or an answer of the proxy has a head longer than 32 KB
- **THEN** Reading stops with an error and the connection is dropped.
- **NEVER** Memory grows without a limit.

#### Scenario: A head that is cut off is an error

<!-- rule: Z7-028 -->

- **WHEN** the other side closes before the head is complete
- **THEN** It is an error.
- **NEVER** A half answer is taken as a whole one.

### Requirement: The connection test shows the way taken and the reason of a failure

The Test button SHALL open a real connection with the settings in force, SHALL name the way it took and how Handy signed in, and SHALL show the actual reason when it fails.

#### Scenario: Test opens github.com with the settings in force

<!-- rule: Z4-268 -->

- **WHEN** Test is pressed on the Proxy page
- **THEN** Handy opens https://github.com/, where updates come from, with the settings in force, and names the way: directly, directly because of the no-proxy list, through the proxy of an environment variable, or through which proxy. Nothing is opened without pressing Test.
- **NEVER** The test takes another way than the update check and the downloads.

#### Scenario: The result names the way

<!-- rule: Z8-260 -->

- **WHEN** the connection test ended
- **THEN** The text names the way: through which proxy, directly, directly because of the no-proxy list, or through the proxy in the HTTPS_PROXY variable.
- **NEVER** A result without the way.

#### Scenario: A good test shows the HTTP status and the sign-in

<!-- rule: Z8-262 -->

- **WHEN** the test worked
- **THEN** The HTTP status is shown, and how Handy signed in to the proxy only if it asked.

#### Scenario: A failed test shows the way and the reason in the error colour

<!-- rule: Z8-261 -->

- **WHEN** the connection test failed
- **THEN** The text says "Failed", the way and the reason, in the colour for errors.
- **NEVER** A bare failure without a reason.

#### Scenario: Behind a proxy the proxy's own reason is shown

<!-- rule: Z4-273 -->

- **WHEN** The proxy refuses the sign-in, the site or the connection during the test
- **THEN** The reason of the proxy itself is shown, such as a refused sign-in.
- **NEVER** Only "tunnel failed" is shown.

#### Scenario: The sign-in is shown only for a way through a proxy

<!-- rule: Z4-272 -->

- **WHEN** The proxy test passes
- **THEN** The sign-in used (Negotiate, NTLM, Basic) is shown only when the way went through a proxy.
- **NEVER** A sign-in of an earlier connection is shown for a direct one.

#### Scenario: The first proxy in the order is named

<!-- rule: Z8-089 -->

- **WHEN** The tested site goes through a proxy, or a setup script names several
- **THEN** The address and port of the first proxy in the order are shown, also when a later one had to be used.
- **NEVER** The proxy is not named.

#### Scenario: A site in NO_PROXY is shown as direct

<!-- rule: Z8-088 -->

- **WHEN** The variable NO_PROXY sends the tested site around the proxy
- **THEN** The way shown is "directly (on the no-proxy list)", without a proxy name.

#### Scenario: An exception or the script can send the tested site directly

<!-- rule: Z8-090 -->

- **WHEN** the exception list or the setup script of the proxy sends the tested site direct
- **THEN** The route shown is "directly (on the no-proxy list)".

#### Scenario: The test ends by itself

<!-- rule: Z4-270 -->

- **WHEN** The proxy test cannot reach anything
- **THEN** Connecting is given up after 15 s and the request ends after 30 s at the latest; a setup script that does not answer can add up to 20 s before that.
- **NEVER** The button says Testing for minutes.

#### Scenario: A new test clears the old result

<!-- rule: K5-111 -->

- **WHEN** the connection test is started again
- **THEN** The old result goes away at once and the button is off until the new one is there.
- **NEVER** An old 'works' is read as the answer to the new settings.

#### Scenario: A test that cannot even start says why

<!-- rule: Z4-271 -->

- **WHEN** The proxy test cannot even make a connection client with these settings
- **THEN** It fails with the full reason and the route.
- **NEVER** The page gets no answer.

#### Scenario: The sign-in method is named as Negotiate, NTLM or Basic

<!-- rule: Z7-046 -->

- **WHEN** a tunnel opened after a sign-in
- **THEN** The method is reported as Negotiate, NTLM or Basic; without a sign-in none is reported.

#### Scenario: Method and error always belong to the same connection

<!-- rule: Z7-001 -->

- **WHEN** a tunnel opens or fails
- **THEN** The kept sign-in method and the kept error are replaced together by this result.
- **NEVER** An old error or an old sign-in method shown beside a newer result.

#### Scenario: After a connection without a sign-in no old method is reported

<!-- rule: Z7-002 -->

- **WHEN** the proxy test asks how the last tunnel signed in
- **THEN** It gets the method of the last tunnel, or nothing when that tunnel failed or needed no sign-in.
- **NEVER** A method that belongs to an earlier tunnel.

#### Scenario: The reason of the last connection is available to the test

<!-- rule: Z7-003 -->

- **WHEN** the proxy test asks why the last tunnel failed
- **THEN** It gets the reason of the last tunnel, or nothing when that one opened.

### Requirement: The Proxy page shows what is in use and only the fields that matter

The Proxy page SHALL show the proxy found in Windows or the fields of the manual proxy, depending on the mode, and SHALL store a typed value only when its field is left, so that no request goes to a half-typed address.

#### Scenario: All proxy controls are in one group with an explanation

<!-- rule: K2-123 -->

- **WHEN** the Proxy page is opened on Windows
- **THEN** It says what the setting is for and has all proxy controls in one group.

#### Scenario: In the Windows mode the proxy found in Windows is shown

<!-- rule: G-174 -->

- **WHEN** The mode is Use Windows settings
- **THEN** The page shows what Windows uses; the fields for an own proxy are hidden.

#### Scenario: In the manual mode address, port and exceptions can be entered

<!-- rule: G-175 -->

- **WHEN** proxy mode is Manual
- **THEN** Address, port and exceptions can be entered; in other modes they are hidden.

#### Scenario: Script and fixed proxy of Windows are both named

<!-- rule: Z8-258 -->

- **WHEN** Windows uses a setup script, a fixed proxy or both
- **THEN** Each one that is set is named, the script first.

#### Scenario: Without script and proxy the page says no proxy

<!-- rule: Z8-259 -->

- **WHEN** Windows uses neither a script nor a proxy for https
- **THEN** The page says "no proxy", also when an exception list is left over; exceptions are shown only beside a proxy.

#### Scenario: With proxies per protocol the HTTPS one is shown

<!-- rule: Z8-094 -->

- **WHEN** Windows names different proxies per protocol
- **THEN** The one for https is shown, as address:port; without one none is shown.
- **NEVER** The http proxy is shown although Handy does not use it.

#### Scenario: Parts that Windows does not use are left out

<!-- rule: Z8-093 -->

- **WHEN** Windows has no setup script or no exception list
- **THEN** The page leaves that part out.
- **NEVER** "setup script" with nothing after it.

#### Scenario: A typed value counts when the field is left

<!-- rule: K5-110 -->

- **WHEN** proxy address, port, exceptions or user name are typed
- **THEN** Nothing is stored while typing; the value is stored when the field is left, and a value changed elsewhere appears in the field.
- **NEVER** Each key changes the proxy in use, so running requests go to half an address.

#### Scenario: Spaces around the exceptions are removed

<!-- rule: K5-112 -->

- **WHEN** the exceptions of the own proxy were changed and the field is left
- **THEN** They are stored without spaces at the ends; an unchanged list is not stored again.
- **NEVER** A space makes the first or last exception useless, and an internal address goes to the proxy.

#### Scenario: An impossible port is not taken

<!-- rule: G-176 -->

- **WHEN** the proxy port is not between 1 and 65535
- **THEN** The box goes back to the stored port.

#### Scenario: The sign-in can be chosen for the Windows proxy and for a manual one

<!-- rule: E-005 -->

- **WHEN** The mode is Use Windows settings or Manual proxy
- **THEN** The sign-in choice is offered in both modes, also for user name and password.
- **NEVER** A Windows proxy that asks for a name and password cannot be signed in to.

#### Scenario: The Windows account needs no name and password fields

<!-- rule: G-178 -->

- **WHEN** the proxy sign-in is Windows account
- **THEN** User name and password fields are hidden.

#### Scenario: Without a proxy no sign-in is asked for

<!-- rule: G-177 -->

- **WHEN** The mode is No proxy
- **THEN** No sign-in settings are shown.

### Requirement: macOS and Linux keep the proxy handling of the system

On macOS and Linux Handy SHALL offer no proxy settings of its own and SHALL send its requests the ordinary way, whatever proxy settings a restored Windows backup contains.

#### Scenario: Requests go the ordinary way

<!-- rule: P-034 -->

- **WHEN** Handy runs on macOS or Linux
- **THEN** Requests go out with the ordinary proxy handling of the HTTP library Handy uses; there is no bridge, and the stored proxy settings of Handy do nothing.
- **NEVER** A proxy setting restored from a Windows backup changes the way.

#### Scenario: The Proxy page is not offered

<!-- rule: G-045 -->

- **WHEN** Handy does not run on Windows
- **THEN** The Proxy page is in no menu, tab or search result.
- **NEVER** A form is offered that has no effect.

#### Scenario: The way is always reported as direct

<!-- rule: Z8-092 -->

- **WHEN** the route is asked for on macOS or Linux
- **THEN** The answer is always "direct", whatever the system uses.

#### Scenario: No system proxy is reported

<!-- rule: Z8-095 -->

- **WHEN** the system proxy is asked for on macOS or Linux
- **THEN** Nothing is reported.

### Requirement: Proxies that cannot handle HTTP/2 do not get it

Handy SHALL use HTTP/1.1 for its requests, because some company proxies break HTTP/2. Only the NVIDIA speech engine, whose service requires HTTP/2, SHALL use it.

#### Scenario: Everything except NVIDIA uses HTTP/1.1

<!-- rule: D-434 -->

- **WHEN** Handy sends a request to any service except NVIDIA speech recognition
- **THEN** It speaks HTTP/1.1.
- **NEVER** It switches to HTTP/2 because a server or proxy offers it.

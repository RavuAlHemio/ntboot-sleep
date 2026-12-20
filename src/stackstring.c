#include <stddef.h>
#include <ntdef.h>

typedef struct stackstring stackstring;

size_t stackstring_wchar_count(const stackstring *s);
void stackstring_wchar_encode(const stackstring *s, wchar_t *buf);
NTAPI NTSTATUS NtDisplayString(const UNICODE_STRING *unicode_string);

NTSTATUS stackstring_print(const stackstring *s) {
    size_t wchar_count = stackstring_wchar_count(s);

    {
        UNICODE_STRING us;
#ifdef _MSC_VER
        wchar_t *buf = _alloca(wchar_count * sizeof(wchar_t));
#else
        wchar_t buf[wchar_count];
#endif

        stackstring_wchar_encode(s, &buf[0]);

        us.Length = wchar_count * sizeof(wchar_t);
        us.MaximumLength = wchar_count * sizeof(wchar_t);
        us.Buffer = &buf[0];

        return NtDisplayString(&us);
    }
}
